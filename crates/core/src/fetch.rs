//! Gets Albi's original firmware file. The project does not distribute that file.

use crate::{Error, Pen, Result, firmware::check_original};
use std::{fs, path::Path, time::Duration};

pub fn original(pen: &Pen, cache: &Path) -> Result<Vec<u8>> {
    let file = cache.join(format!("{}.chp", pen.id));
    if let Ok(bytes) = fs::read(&file)
        && check_original(pen, &bytes).is_ok()
    {
        return Ok(bytes);
    }
    let bytes = download(pen).map_err(|e| Error::Download(e.to_string()))?;
    check_original(pen, &bytes)?;
    fs::create_dir_all(cache)?;
    fs::write(&file, &bytes)?;
    Ok(bytes)
}

fn download(pen: &Pen) -> std::result::Result<Vec<u8>, ureq::Error> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(300)))
        .user_agent("pen-tuner")
        .build()
        .into();
    agent
        .get(&pen.url)
        .call()?
        .body_mut()
        .with_config()
        .limit(pen.size as u64 + 1)
        .read_to_vec()
}
