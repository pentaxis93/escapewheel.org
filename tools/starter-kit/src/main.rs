use sha2::{Digest, Sha256};
use starter_kit::archive::{Kit, MAX_GUIDE, MAX_GUIDE_PDF};
use std::{
    env, fs,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    process::ExitCode,
};
use tempfile::NamedTempFile;

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (audio, guide, pdf, out) = match args.as_slice() {
        [a, audio, g, guide, o, out] if a == "--audio" && g == "--guide" && o == "--out" => {
            (audio, guide, None, out)
        }
        [a, audio, g, guide, p, pdf, o, out]
            if a == "--audio" && g == "--guide" && p == "--guide-pdf" && o == "--out" =>
        {
            (audio, guide, Some(pdf.as_ref()), out)
        }
        _ => {
            eprintln!(
                "usage: starter-kit --audio <directory> --guide <text file> [--guide-pdf <PDF file>] --out <new ZIP>"
            );
            return ExitCode::from(2);
        }
    };
    match build(audio.as_ref(), guide.as_ref(), pdf, out.as_ref()) {
        Ok(digests) => {
            println!("guide {}", digests.guide);
            if let Some(pdf) = digests.pdf {
                println!("guide-pdf {pdf}");
            }
            println!("archive {}", digests.archive);
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("starter-kit: {why}");
            ExitCode::FAILURE
        }
    }
}

fn outside(root: &Path, path: &Path, what: &str) -> Result<PathBuf, String> {
    let resolved = path
        .canonicalize()
        .map_err(|_| format!("cannot locate {what}"))?;
    if resolved.starts_with(root) {
        return Err(format!("keep {what} outside the source checkout"));
    }
    Ok(resolved)
}

fn destination(root: &Path, out: &Path) -> Result<PathBuf, String> {
    let out = root.join(out);
    let name = out.file_name().ok_or("expected an output filename")?;
    // file_name normalizes away a trailing separator or "/.".
    if !out
        .as_os_str()
        .as_encoded_bytes()
        .ends_with(name.as_encoded_bytes())
    {
        return Err("expected an output filename".into());
    }
    let parent = outside(root, out.parent().unwrap(), "output")?;
    let dest = parent.join(name);
    match dest.symlink_metadata() {
        Ok(_) => Err("output already exists".into()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(dest),
        Err(_) => Err("cannot check output".into()),
    }
}

fn read_guide(root: &Path, guide: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let meta = guide
        .symlink_metadata()
        .map_err(|_| "cannot inspect guide")?;
    if !starter_kit::regular_input(&meta) || meta.len() > limit {
        return Err(format!(
            "expected a regular guide file without links, at most {limit} bytes"
        ));
    }
    let path = outside(root, guide, "guide")?;
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|_| "cannot read guide")?;
    Ok(bytes)
}

struct Digests {
    guide: String,
    pdf: Option<String>,
    archive: String,
}

fn build(audio: &Path, guide: &Path, pdf: Option<&Path>, out: &Path) -> Result<Digests, String> {
    let root = env::current_dir()
        .and_then(fs::canonicalize)
        .map_err(|_| "cannot locate source checkout")?;
    let dest = destination(&root, out)?;
    if !audio.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err("expected an audio directory".into());
    }
    let audio = outside(&root, audio, "audio")?;
    let bytes = read_guide(&root, guide, MAX_GUIDE)?;
    let pdf = pdf
        .map(|path| read_guide(&root, path, MAX_GUIDE_PDF))
        .transpose()?;
    let guide_hash = site::source::sha256(&bytes);
    let pdf_hash = pdf.as_deref().map(site::source::sha256);
    let kit = Kit::load_with_pdf(&root, &audio, bytes, pdf)?;
    let mut candidate =
        NamedTempFile::new_in(dest.parent().unwrap()).map_err(|_| "cannot create temporary ZIP")?;
    kit.write(candidate.as_file_mut())?;
    let reopen = || {
        candidate
            .reopen()
            .map_err(|_| "cannot reopen temporary ZIP")
    };
    kit.verify(reopen()?)?;
    let mut hash = Sha256::new();
    let mut file = reopen()?;
    let mut buf = [0; 16384];
    loop {
        let n = file.read(&mut buf).map_err(|_| "cannot hash ZIP")?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    let archive_hash = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    release(candidate, &dest)?;
    Ok(Digests {
        guide: guide_hash,
        pdf: pdf_hash,
        archive: archive_hash,
    })
}

fn release(candidate: NamedTempFile, out: &Path) -> Result<(), String> {
    candidate
        .persist_noclobber(out)
        .map(|_| ())
        .map_err(|_| "cannot release ZIP at a new path".into())
}

#[test]
fn a_competing_release_wins_even_after_the_initial_check() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("album.zip");
    let candidate = NamedTempFile::new_in(&dir).unwrap();
    assert!(!out.exists());
    std::fs::write(&out, b"earlier release").unwrap();
    assert!(release(candidate, &out).is_err());
    assert_eq!(std::fs::read(out).unwrap(), b"earlier release");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}
