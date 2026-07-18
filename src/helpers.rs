use sha2::{Digest, Sha256};

pub fn app_id_hash(app_id: &str, app_secret: &str) -> String {
    let input = format!("{}:{}", app_id, app_secret);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    hex::encode(digest)
}
