// src/middleware/jwt.rs
use actix_web::{
    Error, HttpMessage,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
    error::ErrorUnauthorized,
};
use futures_util::future::{LocalBoxFuture, Ready, ok};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TokenData {
    pub email: String,
    pub exp: usize,
    pub iat: usize,
    pub sub: String,
}

// Struct untuk JWT Claims (sesuaikan dengan struktur JWT Anda)
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub email: String,
    pub exp: usize,
    pub iat: usize,
    pub sub: String,
}

pub struct JwtMiddleware {
    pub secret: String,
}

impl JwtMiddleware {
    pub fn new(secret: String) -> Self {
        Self { secret }
    }
}

impl<S, B> Transform<S, ServiceRequest> for JwtMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = JwtMiddlewareImpl<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(JwtMiddlewareImpl {
            service,
            secret: self.secret.clone(),
        })
    }
}

pub struct JwtMiddlewareImpl<S> {
    service: S,
    secret: String,
}

impl<S, B> Service<ServiceRequest> for JwtMiddlewareImpl<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Extract token dari header Authorization
        let auth_header = req.headers().get("Authorization");

        let token = match auth_header {
            Some(header_value) => {
                match header_value.to_str() {
                    Ok(header_str) => {
                        // Format: "Bearer <token>"
                        if header_str.starts_with("Bearer ") {
                            Some(header_str[7..].to_string())
                        } else {
                            None
                        }
                    }
                    Err(_) => None,
                }
            }
            None => None,
        };

        // Jika tidak ada token, langsung return error
        let token_str = match token {
            Some(t) => t,
            None => {
                println!("❌ No token provided");
                return Box::pin(
                    async move { Err(ErrorUnauthorized("Missing authorization token")) },
                );
            }
        };

        let secret = self.secret.clone();

        // Verifikasi JWT SEBELUM memanggil service
        let decoded = match decode::<Claims>(
            &token_str,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::new(Algorithm::HS256),
        ) {
            Ok(data) => data,
            Err(e) => {
                println!("❌ JWT verification failed: {:?}", e);
                return Box::pin(async move { Err(ErrorUnauthorized("Invalid or expired token")) });
            }
        };

        println!("✅ JWT verified for user: {}", decoded.claims.email);

        // Simpan TokenData ke request extensions SEBELUM memanggil service
        let token_info = TokenData {
            email: decoded.claims.email,
            exp: decoded.claims.exp,
            iat: decoded.claims.iat,
            sub: decoded.claims.sub,
        };

        // Insert ke extensions
        req.extensions_mut().insert(token_info);

        // Panggil service berikutnya
        let fut = self.service.call(req);

        Box::pin(async move {
            let res = fut.await?;
            Ok(res)
        })
    }
}
