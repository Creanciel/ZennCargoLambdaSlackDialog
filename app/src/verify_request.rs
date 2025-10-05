use chrono::Utc;
use hmac::{Hmac, Mac};
use lambda_http::{Body, Request};
use openssl::{hash::MessageDigest, pkey::PKey, sign::Signer};
use sha2::Sha256;

const TIMESTAMP_TOLERANCE: i64 = 300; // 5 min

pub fn verify(request: &Request) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Get values
    let headers = request.headers();
    let signature = headers
        .get("x-slack-signature")
        .ok_or("failed to get signature")?
        .to_str()?;
    let timestamp = headers
        .get("x-slack-request-timestamp")
        .ok_or("failed to get timestamp")?
        .to_str()?;

    let body = match request.body() {
        Body::Empty => "".to_owned(),
        Body::Text(s) => s.clone(),
        Body::Binary(b) => String::from_utf8_lossy(b).into_owned(),
    };

    let signing_secret = std::env::var("SIGNING_SECRET")?;

    // check expiration
    let now = Utc::now().timestamp();
    let req_timestamp: i64 = timestamp.parse()?;
    if (now - req_timestamp).abs() > TIMESTAMP_TOLERANCE {
        return Err("old timestamp".into());
    }

    // parse signature
    let parts = signature.split('=').collect::<Vec<&str>>();
    if parts.len() != 2 {
        return Err("invalid signature".into());
    }

    let basestring = format!("{}:{}:{}", parts[0], timestamp, body);

    let expected = verify_hashing_with_openssl(&signing_secret, &basestring)?;
    // let expected = verify_hashing_with_sha256(&signing_secret, &basestring)?;

    if expected == parts[1] {
        Ok(())
    } else {
        Err("signature mismatch".into())
    }
}

#[allow(unused)]
pub fn verify_hashing_with_openssl(
    signing_secret: &str,
    basestring: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let key = PKey::hmac(signing_secret.as_bytes())?;
    let mut signer = Signer::new(MessageDigest::sha256(), &key)?;
    signer.update(basestring.as_bytes())?;
    let hmac = signer.sign_to_vec()?;
    Ok(hex::encode(hmac))
}

#[allow(unused)]
pub fn verify_hashing_with_sha256(
    signing_secret: &str,
    basestring: &str,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let mut mac = Hmac::<Sha256>::new_from_slice(signing_secret.as_bytes())?;
    mac.update(basestring.as_bytes());
    let result = mac.finalize();
    let hmac_bytes = result.into_bytes();
    Ok(hex::encode(hmac_bytes))
}
