//! Verify Google ID tokens locally using Google's public signing keys.
use crate::core::auth::models::PrincipalRole;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

const KEYS: &str = "https://www.googleapis.com/oauth2/v3/certs";

#[derive(Debug, PartialEq)]
pub(crate) enum GoogleError {
    Invalid,
    Unavailable,
}

#[derive(Deserialize, Debug)]
pub(crate) struct Identity {
    pub sub: String,
    pub email: String,
    email_verified: bool,
    iat: u64,
}

#[derive(Default)]
struct Cache {
    keys: Option<(JwkSet, Instant)>,
    last_attempt: Option<Instant>,
}

#[derive(Clone)]
pub(crate) struct GoogleVerifier {
    audience: String,
    http: reqwest::Client,
    cache: Arc<Mutex<Cache>>,
}

impl GoogleVerifier {
    pub(crate) fn configured() -> Option<Self> {
        let audience = std::env::var("GOOGLE_WEB_CLIENT_ID")
            .ok()?
            .trim()
            .to_owned();
        if !audience.ends_with(".apps.googleusercontent.com")
            || audience.contains(char::is_whitespace)
        {
            return None;
        }
        Some(Self {
            audience,
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(6))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .ok()?,
            cache: Arc::default(),
        })
    }

    async fn refresh(&self, cache: &mut Cache) -> Result<(), GoogleError> {
        use GoogleError::Unavailable;
        cache.last_attempt = Some(Instant::now());
        let response = self
            .http
            .get(KEYS)
            .send()
            .await
            .map_err(|_| Unavailable)?
            .error_for_status()
            .map_err(|_| Unavailable)?;
        let ttl = response
            .headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').find_map(|p| p.trim().strip_prefix("max-age=")))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(300)
            .min(86400);
        let keys: JwkSet = response.json().await.map_err(|_| Unavailable)?;
        if keys.keys.is_empty() {
            return Err(Unavailable);
        }
        cache.keys = Some((keys, Instant::now() + Duration::from_secs(ttl)));
        Ok(())
    }

    pub(crate) async fn verify(&self, token: &str) -> Result<Identity, GoogleError> {
        use GoogleError::Invalid;
        if token.is_empty() || token.len() > 16384 {
            return Err(Invalid);
        }
        let header = decode_header(token).map_err(|_| Invalid)?;
        if header.alg != Algorithm::RS256 {
            return Err(Invalid);
        }
        let kid = header
            .kid
            .filter(|k| !k.is_empty() && k.len() <= 128)
            .ok_or(Invalid)?;
        let key = {
            let mut cache = self.cache.lock().await;
            let fresh = cache
                .keys
                .as_ref()
                .filter(|(_, until)| *until > Instant::now());
            if fresh.is_none_or(|(keys, _)| keys.find(&kid).is_none()) {
                // Do not turn arbitrary key IDs into unbounded outbound traffic.
                if cache
                    .last_attempt
                    .is_some_and(|time| time.elapsed() < Duration::from_secs(15))
                {
                    return Err(if fresh.is_none() {
                        GoogleError::Unavailable
                    } else {
                        Invalid
                    });
                }
                self.refresh(&mut cache).await?;
            }
            let jwk = cache
                .keys
                .as_ref()
                .and_then(|(keys, _)| keys.find(&kid))
                .ok_or(Invalid)?;
            DecodingKey::from_jwk(jwk).map_err(|_| Invalid)?
        };
        validate(
            token,
            &key,
            &self.audience,
            jsonwebtoken::get_current_timestamp(),
        )
    }
}

fn validate(
    token: &str,
    key: &DecodingKey,
    audience: &str,
    now: u64,
) -> Result<Identity, GoogleError> {
    use GoogleError::Invalid;
    let mut rules = Validation::new(Algorithm::RS256);
    rules.set_audience(&[audience]);
    rules.set_issuer(&["accounts.google.com", "https://accounts.google.com"]);
    rules.set_required_spec_claims(&["iss", "aud", "exp", "sub"]);
    rules.leeway = 0;
    rules.validate_nbf = true;
    let identity = decode::<Identity>(token, key, &rules)
        .map_err(|_| Invalid)?
        .claims;
    if !identity.email_verified
        || identity.email.trim().is_empty()
        || identity.email.len() > 320
        || identity.sub.trim().is_empty()
        || identity.sub.len() > 255
        || identity.iat > now + 60
        || now.saturating_sub(identity.iat) > 3660
    {
        return Err(Invalid);
    }
    Ok(identity)
}

#[derive(Clone, PartialEq)]
pub(crate) struct Link {
    pub role: PrincipalRole,
    pub id: String,
    pub phone: String,
    pub version: Vec<u8>,
    pub subject: String,
    pub email: String,
    pub revision: String,
}

#[async_trait::async_trait]
pub(crate) trait Links: Send + Sync {
    async fn for_subject(&self, subject: &str) -> Result<Vec<Link>, GoogleError>;
    async fn for_profile(&self, role: PrincipalRole, id: &str)
    -> Result<Option<Link>, GoogleError>;
    async fn save(&self, link: &Link, expected: Option<&str>) -> Result<bool, GoogleError>;
    async fn remove(
        &self,
        role: PrincipalRole,
        id: &str,
        revision: &str,
    ) -> Result<bool, GoogleError>;
}

#[derive(Clone)]
pub(crate) struct GoogleAuth {
    pub verifier: GoogleVerifier,
    pub links: Arc<dyn Links>,
}

#[cfg(test)]
impl GoogleVerifier {
    pub(crate) fn offline(audience: &str, key: jsonwebtoken::jwk::Jwk) -> Self {
        Self {
            audience: audience.into(),
            http: reqwest::Client::new(),
            cache: Arc::new(Mutex::new(Cache {
                keys: Some((
                    JwkSet { keys: vec![key] },
                    Instant::now() + Duration::from_secs(3600),
                )),
                last_attempt: Some(Instant::now()),
            })),
        }
    }
}
