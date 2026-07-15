use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::password::{hash_password, verify_password};

pub mod jwt {
    use super::*;

    #[derive(Debug, Serialize, Deserialize)]
    pub struct Claims {
        pub sub: String,
        pub exp: usize,
        pub iat: usize,
    }

    pub fn create_token(user_id: Uuid, secret: &str, expiration: i64) -> anyhow::Result<String> {
        let now = chrono::Utc::now();
        let exp = (now + chrono::Duration::seconds(expiration)).timestamp() as usize;
        let iat = now.timestamp() as usize;

        let claims = Claims {
            sub: user_id.to_string(),
            exp: exp,
            iat: iat,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_ref())
        )?;

        Ok(token)
    }

    pub fn verify_token (token: &str, secret: &str) -> anyhow::Result<Uuid> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_ref()),
            &Validation::default()
        )?;

        let user_id = Uuid::parse_str(&token_data.claims.sub)?;
        Ok(user_id)
    }
}

pub mod password {

    use super::*;

    pub fn hash_password(password: &str) -> anyhow::Result<String> {
        Ok(hash(password, DEFAULT_COST)?)
    }

    pub fn verify_password(password: &str, hash: &str) -> anyhow::Result<bool> {
        Ok(verify(password, hash)?)
    }
}


fn main() {

    let v = 0xa1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8u128;

    let id = Uuid::from_u128(v);
    let sec = "Zaccheus123";
    let exp = 10;

    let enc = jwt::create_token(id, sec, exp);
    println!("{enc:?}");

    let dec = jwt::verify_token(&enc.unwrap(), sec);
    if id.to_string() == dec.unwrap().hyphenated().to_string() {
        println!("Verified!");
    } else {
        println!("Wrong token");
    }

    let myPass = hash_password("Zacchaeus");

    println!("Password Hash: {myPass:?}");

    if verify_password("Zacchaeus", myPass.unwrap().as_str()).unwrap() == true {
        println!("Password Verifued!");
    } else {
        println!("Wrong password");
    }
}