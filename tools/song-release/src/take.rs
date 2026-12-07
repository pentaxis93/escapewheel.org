use crate::ports::{Passing, Take};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub struct TakeCommand {
    pub tool: Option<PathBuf>,
    pub workings: String,
}
impl Take for TakeCommand {
    fn take(&self, into: &Path) -> Result<(), Passing> {
        let tool = self
            .tool
            .as_ref()
            .ok_or_else(|| Passing("SONG_RELEASE_TAKE is not set.".into()))?;
        let answer = Command::new("sh")
            .arg(tool)
            .arg(into)
            .arg(&self.workings)
            .output()
            .map_err(|_| Passing("The take tool could not be started.".into()))?;
        if answer.status.success() {
            Ok(())
        } else {
            Err(Passing("The take tool failed.".into()))
        }
    }
}
