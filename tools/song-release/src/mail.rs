use crate::ports::Mail;
use std::{path::PathBuf, process::Command};

pub struct MailCommand {
    pub program: PathBuf,
    pub city: String,
    pub from: String,
}
impl Mail for MailCommand {
    fn send(&self, to: &str, notify: bool, subject: &str, body: &str) -> Result<(), String> {
        let mut command = Command::new(&self.program);
        command.env("GC_CITY", &self.city).args([
            "mail", "send", "--from", &self.from, to, "-s", subject, "-m", body,
        ]);
        if notify {
            command.arg("--notify");
        }
        let answer = command
            .output()
            .map_err(|_| "The city's mail could not be started.")?;
        if answer.status.success() {
            Ok(())
        } else {
            Err("The city's mail could not be sent.".into())
        }
    }
}
