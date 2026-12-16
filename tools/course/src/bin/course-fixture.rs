use std::io::{BufRead, Write};
use std::path::Path;
use std::process::ExitCode;

use axum::http::header;
use axum::routing::get;
use chrono::{TimeDelta, Utc};
use course::auth::Login;
use course::fixture::{self, FixtureClock, InventedMail, InventedPurchases};
use course::http::{App, router};
use course::inventory::activate;
use course::merchant::Environment;
use course::session::Security;
use tokio::net::TcpListener;
use tokio::sync::oneshot;

#[path = "support/cluster.rs"]
mod cluster;

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [directory] = args.as_slice() else {
        eprintln!("usage: course-fixture SOCKET-DIRECTORY");
        return ExitCode::from(2);
    };
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_max_level(tracing::Level::WARN)
        .init();
    match run(Path::new(directory)).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("course-fixture: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(directory: &Path) -> cluster::TestResult {
    let directory = cluster::private_cluster(directory)?;
    let (_, owner, web) = cluster::create(&directory).await?;
    let editions = directory.join("editions");
    std::fs::create_dir(&editions)?;
    let bundle = directory.join("bundle");
    let digest = fixture::edition(&bundle).map_err(|_| "could not build the fixture edition")?;
    activate(&owner, &bundle, &editions, &digest)
        .await
        .map_err(|_| "could not activate the fixture edition")?;
    let damaged = directory.join("damaged");
    let damaged_digest =
        fixture::edition(&damaged).map_err(|_| "could not build the damaged edition")?;
    std::fs::write(damaged.join("2/index.html"), b"invented corrupted edition")?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let origin = format!("http://{}", listener.local_addr()?);
    let security = Security::fixture([66; 32], &origin).ok_or("invalid fixture origin")?;
    let login = Login::new(
        web.clone(),
        security.clone(),
        fixture::SELLER,
        Environment::Sandbox,
    )
    .await?;
    let mail = InventedMail::default();
    let clock = FixtureClock::new(Utc::now());
    let app = router(App {
        pool: web.clone(),
        security,
        login,
        purchases: InventedPurchases,
        sender: mail.clone(),
        clock: clock.clone(),
        editions: editions.clone(),
        help: "https://help.example.invalid/".to_owned(),
        webhook: None,
    })
    .route(
        "/counts/pages.json",
        get(async || {
            (
                [(header::CONTENT_TYPE, "application/json")],
                include_str!("../../../frames/fixtures/course-counts/pages.json"),
            )
        }),
    );

    // Browser traffic goes to the application. Controls use the parent process's pipe.
    let (stop, done) = oneshot::channel();
    println!("ready {origin}");
    std::io::stdout().flush()?;
    let runtime = tokio::runtime::Handle::current();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            match line.as_str() {
                "code first" => println!(
                    "code {}",
                    mail.take_code(fixture::FIRST).unwrap_or_default()
                ),
                "code second" => println!(
                    "code {}",
                    mail.take_code(fixture::SECOND).unwrap_or_default()
                ),
                "try damaged edition" => {
                    let preserved = runtime.block_on(async {
                        activate(&owner, &damaged, &editions, &damaged_digest)
                            .await
                            .is_err()
                            && course::store::active_digest(&web)
                                .await
                                .is_ok_and(|current| current.as_deref() == Some(digest.as_str()))
                    });
                    println!("{}", if preserved { "unchanged" } else { "failed" });
                }
                "code changed" => println!(
                    "code {}",
                    mail.take_code("changed-reader@example.invalid")
                        .unwrap_or_default()
                ),
                "pass twenty minutes" => {
                    clock.advance(TimeDelta::minutes(20));
                    println!("ok");
                }
                "next day" => {
                    clock.advance(TimeDelta::days(1));
                    println!("ok");
                }
                "stop" => break,
                _ => println!("unknown fixture control"),
            }
        }
        let _ = stop.send(());
    });
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = done.await;
        })
        .await?;
    Ok(())
}
