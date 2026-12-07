use crate::{
    ports::{Passing, Site},
    settings::Places,
};
use std::{io::Read, time::Duration};

/// The public site's text, bounded both in time and in bytes.
pub struct Web {
    agent: ureq::Agent,
    feed: String,
}
impl Web {
    pub fn new(places: &Places) -> Self {
        let agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .proxy(None)
            .timeout_global(Some(Duration::from_secs(30)))
            .build()
            .into();
        Self {
            agent,
            feed: places.feed.clone(),
        }
    }
    fn text(&self, address: &str) -> Result<String, Passing> {
        let fail = || Passing("The site did not return readable text within its limits.".into());
        let mut answer = self.agent.get(address).call().map_err(|_| fail())?;
        if answer.status().as_u16() != 200 {
            return Err(Passing("The site did not answer with status 200.".into()));
        }
        const LIMIT: u64 = 2 * 1024 * 1024;
        let mut bytes = Vec::new();
        answer
            .body_mut()
            .as_reader()
            .take(LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| fail())?;
        if bytes.len() as u64 > LIMIT {
            return Err(fail());
        }
        String::from_utf8(bytes).map_err(|_| fail())
    }
}
impl Site for Web {
    fn feed(&self) -> Result<String, Passing> {
        self.text(&self.feed)
    }
    fn twin(&self, address: &str) -> Result<String, Passing> {
        self.text(address)
    }
}
