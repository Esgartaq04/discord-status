use serde::de::DeserializeOwned;
use std::time::Duration;

pub enum NetError {
    Status(u16),
    Unreachable,
}

pub fn get_json<T: DeserializeOwned>(url: &str, query: &[(&str, &str)], seconds: u64) -> Result<T, NetError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(seconds)))
        .build()
        .into();
    let mut response = agent
        .get(url)
        .query_pairs(query.iter().copied())
        .call()
        .map_err(|err| match err {
            ureq::Error::StatusCode(status) => NetError::Status(status),
            _ => NetError::Unreachable,
        })?;
    // Discord's game list is over 13 MB, more than the default limit.
    let body = response.body_mut().with_config().limit(64 * 1024 * 1024);
    body.read_json().map_err(|_| NetError::Unreachable)
}
