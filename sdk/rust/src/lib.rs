use std::{collections::BTreeMap, fmt, time::Duration};

use reqwest::header::{AUTHORIZATION, HeaderValue, RETRY_AFTER};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

const ENDPOINT: &str = "https://api.praytime.io/v1/times";
const MAX_BODY: usize = 64 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid PrayTime API key")]
    InvalidKey,
    #[error("invalid or incomplete prayer time query")]
    InvalidQuery,
    #[error("PrayTime request failed")]
    Transport(#[from] reqwest::Error),
    #[error("PrayTime response exceeds 64 KiB")]
    TooLarge,
    #[error("invalid PrayTime response")]
    Decode(#[from] serde_json::Error),
    #[error("PrayTime returned HTTP {status}")]
    Api {
        status: u16,
        message: Option<String>,
        fields: BTreeMap<String, Vec<String>>,
        /// Seconds until a retry can be attempted.
        retry_after: Option<u64>,
    },
}

#[derive(Deserialize, Default)]
struct Problem {
    message: Option<String>,
    #[serde(default)]
    error: BTreeMap<String, Vec<String>>,
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    authorization: HeaderValue,
}

impl Client {
    pub fn new(key: impl AsRef<str>) -> Result<Self, Error> {
        let key = key.as_ref();
        if key.is_empty() || key.len() > 1024 || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::InvalidKey);
        }
        let mut authorization =
            HeaderValue::from_str(&format!("Bearer {key}")).map_err(|_| Error::InvalidKey)?;
        authorization.set_sensitive(true);
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()?;
        Ok(Self {
            http,
            authorization,
        })
    }

    pub fn times(&self) -> TimesRequest<'_> {
        TimesRequest {
            client: self,
            query: Query::default(),
        }
    }
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Query<'a> {
    latitude: Option<f64>,
    longitude: Option<f64>,
    date: Option<&'a str>,
    timezone: Option<&'a str>,
    method: Option<&'a str>,
    school: Option<&'a str>,
    latitude_adjustment: Option<&'a str>,
    midnight_mode: Option<&'a str>,
    format: Option<&'a str>,
    shafaq: Option<&'a str>,
}

impl Query<'_> {
    fn valid(&self) -> bool {
        let options = [
            self.timezone,
            self.method,
            self.school,
            self.latitude_adjustment,
            self.midnight_mode,
            self.format,
            self.shafaq,
        ];
        self.latitude.is_some_and(|n| n.abs() <= 90.0)
            && self.longitude.is_some_and(|n| n.abs() <= 180.0)
            && self.date.is_some_and(|d| d.len() == 10)
            && options.into_iter().flatten().all(|s| s.len() <= 80)
    }
}

#[must_use]
pub struct TimesRequest<'a> {
    client: &'a Client,
    query: Query<'a>,
}

impl<'a> TimesRequest<'a> {
    pub fn latitude(mut self, value: f64) -> Self {
        self.query.latitude = Some(value);
        self
    }
    pub fn longitude(mut self, value: f64) -> Self {
        self.query.longitude = Some(value);
        self
    }
    pub fn date(mut self, value: &'a str) -> Self {
        self.query.date = Some(value);
        self
    }
    pub fn timezone(mut self, value: &'a str) -> Self {
        self.query.timezone = Some(value);
        self
    }
    pub fn method(mut self, value: &'a str) -> Self {
        self.query.method = Some(value);
        self
    }
    pub fn school(mut self, value: &'a str) -> Self {
        self.query.school = Some(value);
        self
    }
    pub fn latitude_adjustment(mut self, value: &'a str) -> Self {
        self.query.latitude_adjustment = Some(value);
        self
    }
    pub fn midnight_mode(mut self, value: &'a str) -> Self {
        self.query.midnight_mode = Some(value);
        self
    }
    pub fn format(mut self, value: &'a str) -> Self {
        self.query.format = Some(value);
        self
    }
    pub fn shafaq(mut self, value: &'a str) -> Self {
        self.query.shafaq = Some(value);
        self
    }

    pub async fn send(self) -> Result<TimesResponse, Error> {
        self.send_to(ENDPOINT).await
    }

    async fn send_to(self, url: &str) -> Result<TimesResponse, Error> {
        if !self.query.valid() {
            return Err(Error::InvalidQuery);
        }
        let response = self
            .client
            .http
            .get(url)
            .header(AUTHORIZATION, self.client.authorization.clone())
            .query(&self.query)
            .send()
            .await?;
        decode(response).await
    }
}

async fn read_body(response: &mut reqwest::Response) -> Result<Vec<u8>, Error> {
    let mut body = Vec::new();
    for _ in 0..=MAX_BODY {
        let Some(chunk) = response.chunk().await? else {
            return Ok(body);
        };
        if chunk.len() > MAX_BODY - body.len() {
            return Err(Error::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Err(Error::TooLarge)
}

async fn decode(mut response: reqwest::Response) -> Result<TimesResponse, Error> {
    let status = response.status().as_u16();
    let body = read_body(&mut response).await?;
    if status == 200 {
        return Ok(serde_json::from_slice(&body)?);
    }
    let retry_after = response
        .headers()
        .get(RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok());
    let problem = serde_json::from_slice::<Problem>(&body).unwrap_or_default();
    Err(Error::Api {
        status,
        retry_after,
        message: problem.message,
        fields: problem.error,
    })
}

#[derive(Debug, Deserialize)]
pub struct TimesResponse {
    pub times: PrayerTimes,
    pub meta: Metadata,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum TimeValue {
    Text(String),
    Number(f64),
}

impl fmt::Display for TimeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(s) => s.fmt(f),
            Self::Number(n) => n.fmt(f),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PrayerTimes {
    pub imsak: TimeValue,
    pub fajr: TimeValue,
    pub sunrise: TimeValue,
    pub dhuhr: TimeValue,
    pub asr: TimeValue,
    pub sunset: TimeValue,
    pub maghrib: TimeValue,
    pub isha: TimeValue,
    pub midnight: TimeValue,
    #[serde(rename = "Firstthird")]
    pub first_third: TimeValue,
    #[serde(rename = "Lastthird")]
    pub last_third: TimeValue,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    pub method: Method,
    pub latitude_adjustment_method: String,
    pub midnight_mode: String,
    pub school: String,
    pub offset: BTreeMap<String, f64>,
}

#[derive(Debug, Deserialize)]
pub struct Method {
    pub id: i32,
    pub name: String,
    pub params: BTreeMap<String, TimeValue>,
    pub location: Option<Coordinates>,
}

#[derive(Debug, Deserialize)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}
