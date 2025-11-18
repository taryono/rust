use crate::middleware::jwt::Claims;
use crate::middleware::jwt::TokenData;
use crate::repositories::user::UserRepository;
use actix_web::{HttpMessage, HttpResponse, Responder, web};
use bcrypt::{DEFAULT_COST, hash, verify};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use sea_orm::*;
use serde::{Deserialize, Serialize};
use std::env;

// ========================
// Structs
// ========================

#[derive(Deserialize)]
pub struct RegisterData {
    pub name: String,
    pub email: String,
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginData {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct UserCreate {
    pub name: String,
    pub email: String,
    pub username: String,
    pub password: String,
    pub is_verified: bool,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Serialize, Deserialize)]
pub struct TokenResponse {
    pub token: String,
    pub refresh_token: String,
}

#[derive(Serialize)]
pub struct UserResponse {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub username: String,
    pub is_verified: bool,
}

// ========================
// Register
// ========================
pub async fn register(
    db: web::Data<DatabaseConnection>,
    data: web::Json<RegisterData>,
) -> impl Responder {
    // Validation
    if data.email.trim().is_empty()
        || data.password.trim().is_empty()
        || data.name.trim().is_empty()
        || data.username.trim().is_empty()
    {
        return HttpResponse::BadRequest().json(ErrorResponse {
            error: "All fields are required".to_string(),
        });
    }

    // Check if user already exists
    match UserRepository::find_by_email(&db, &data.email).await {
        Ok(Some(_)) => {
            return HttpResponse::BadRequest().json(ErrorResponse {
                error: "Email already registered".to_string(),
            });
        }
        Err(e) => {
            eprintln!("Database error checking email: {:?}", e);
            return HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Registration failed".to_string(),
            });
        }
        _ => {}
    }

    // Hash password
    let hashed_pwd = match hash(&data.password, DEFAULT_COST) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("Hashing error: {:?}", e);
            return HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Failed to process password".to_string(),
            });
        }
    };

    // Create user
    let result = UserRepository::create(
        &db,
        data.email.clone(),
        data.name.clone(),
        data.username.clone(),
        hashed_pwd,
    )
    .await;

    match result {
        Ok(user) => HttpResponse::Created().json(serde_json::json!({
            "message": "User registered successfully. Please verify your email.",
            "user": {
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "username": user.username
            }
        })),
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            HttpResponse::InternalServerError().json(ErrorResponse {
                error: format!("Registration failed: {}", e),
            })
        }
    }
}

// ========================
// Login
// ========================
pub async fn login(
    db: web::Data<DatabaseConnection>,
    data: web::Json<LoginData>,
) -> impl Responder {
    // Validation
    if data.email.trim().is_empty() || data.password.trim().is_empty() {
        return HttpResponse::BadRequest().json(ErrorResponse {
            error: "Email and password are required".to_string(),
        });
    }

    // Find user
    let user = match UserRepository::find_by_email(&db, &data.email).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return HttpResponse::Unauthorized().json(ErrorResponse {
                error: "Invalid credentials".to_string(),
            });
        }
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            return HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Login failed".to_string(),
            });
        }
    };

    // Verify password
    let valid = match verify(&data.password, &user.password) {
        Ok(valid) => valid,
        Err(e) => {
            eprintln!("Password verification error: {:?}", e);
            return HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Login failed".to_string(),
            });
        }
    };

    if !valid {
        return HttpResponse::Unauthorized().json(ErrorResponse {
            error: "Invalid credentials".to_string(),
        });
    }

    // Check if email is verified
    if !user.is_verified {
        return HttpResponse::Forbidden().json(ErrorResponse {
            error: "Please verify your email first".to_string(),
        });
    }

    // Create tokens
    let tokens = create_tokens(&user.email, user.id);

    HttpResponse::Ok().json(serde_json::json!({
        "user": {
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "username": user.username,
            "is_verified": user.is_verified
        },
        "token": tokens.token,
        "refresh_token": tokens.refresh_token
    }))
}

// ========================
// Refresh Token
// ========================
pub async fn refresh_token(data: web::Json<TokenResponse>) -> impl Responder {
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_secret_key".to_string());

    let decoded = decode::<Claims>(
        &data.refresh_token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    );

    match decoded {
        Ok(token_data) => {
            // Extract user_id from claims (assuming you add it)
            let user_id = token_data.claims.sub.parse::<i32>().unwrap_or(0);
            let new_tokens = create_tokens(&token_data.claims.email, user_id);
            HttpResponse::Ok().json(new_tokens)
        }
        Err(e) => {
            eprintln!("Token decode error: {:?}", e);
            HttpResponse::Unauthorized().json(ErrorResponse {
                error: "Invalid or expired refresh token".to_string(),
            })
        }
    }
}

// ========================
// Logout
// ========================
pub async fn logout() -> impl Responder {
    // In stateless JWT, logout is handled client-side by removing the token
    // For stateful approach, you would invalidate the token in a blacklist/redis
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Logout successful. Please remove the token from client."
    }))
}

pub async fn me(req: actix_web::HttpRequest, db: web::Data<DatabaseConnection>) -> impl Responder {
    // Get token data from request extensions (set by auth middleware)
    let token_data = match req.extensions().get::<TokenData>() {
        Some(data) => data.clone(),
        None => {
            return HttpResponse::Unauthorized().json(ErrorResponse {
                error: "Unauthorized - No token data".to_string(),
            });
        }
    };

    // Find user by email
    match UserRepository::find_by_email(&db, &token_data.email).await {
        Ok(Some(user)) => HttpResponse::Ok().json(serde_json::json!({
            "user": {
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "username": user.username,
                "is_verified": user.is_verified
            }
        })),
        Ok(None) => HttpResponse::NotFound().json(ErrorResponse {
            error: "User not found".to_string(),
        }),
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Failed to fetch user".to_string(),
            })
        }
    }
}

pub async fn verify_email(
    db: web::Data<DatabaseConnection>,
    path: web::Path<String>,
) -> impl Responder {
    let token = path.into_inner();

    // Decode verification token
    let secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_secret_key".to_string());

    let decoded = match decode::<Claims>(
        &token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    ) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Token decode error: {:?}", e);
            return HttpResponse::BadRequest().json(ErrorResponse {
                error: "Invalid or expired verification token".to_string(),
            });
        }
    };

    let email = decoded.claims.email;

    // Find and update user
    match UserRepository::find_by_email(&db, &email).await {
        Ok(Some(user)) => {
            if user.is_verified {
                return HttpResponse::Ok().json(serde_json::json!({
                    "message": "Email already verified"
                }));
            }

            // Update user verification status
            match UserRepository::verify_email(&db, user.id).await {
                Ok(_) => HttpResponse::Ok().json(serde_json::json!({
                    "message": "Email verified successfully"
                })),
                Err(e) => {
                    eprintln!("Database error: {:?}", e);
                    HttpResponse::InternalServerError().json(ErrorResponse {
                        error: "Failed to verify email".to_string(),
                    })
                }
            }
        }
        Ok(None) => HttpResponse::NotFound().json(ErrorResponse {
            error: "User not found".to_string(),
        }),
        Err(e) => {
            eprintln!("Database error: {:?}", e);
            HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Failed to verify email".to_string(),
            })
        }
    }
}

// ========================
// Token Creation Helper
// ========================
pub fn create_tokens(email: &str, user_id: i32) -> TokenResponse {
    let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_secret_key".to_string());

    // Access token (15 minutes)
    let access_claims = Claims {
        email: email.to_string(),
        sub: user_id.to_string(), // Use user_id as subject
        iat: Utc::now().timestamp() as usize,
        exp: (Utc::now() + Duration::minutes(15)).timestamp() as usize,
    };

    // Refresh token (7 days)
    let refresh_claims = Claims {
        email: email.to_string(),
        sub: user_id.to_string(),
        iat: Utc::now().timestamp() as usize,
        exp: (Utc::now() + Duration::days(7)).timestamp() as usize,
    };

    let access_token = encode(
        &Header::default(),
        &access_claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()),
    )
    .expect("Failed to create access token");

    let refresh_token_str = encode(
        &Header::default(),
        &refresh_claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()),
    )
    .expect("Failed to create refresh token");

    TokenResponse {
        token: access_token,
        refresh_token: refresh_token_str,
    }
}

// ========================
// Create Verification Token
// ========================
pub fn create_verification_token(email: &str) -> String {
    let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_secret_key".to_string());

    let claims = Claims {
        email: email.to_string(),
        sub: email.to_string(),
        iat: Utc::now().timestamp() as usize,
        exp: (Utc::now() + Duration::hours(24)).timestamp() as usize, // 24 hours
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_ref()),
    )
    .expect("Failed to create verification token")
}
