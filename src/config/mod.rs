// src/config/cors.rs
use actix_cors::Cors;
use actix_web::http::header;

pub fn cors_config() -> Cors {
    let allowed_origins = vec![
        "http://localhost:3000",
        "http://localhost:5173",
        "https://yourdomain.com",
    ];

    let mut cors = Cors::default();

    for origin in allowed_origins {
        cors = cors.allowed_origin(origin);
    }

    cors.allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
        .allowed_headers(vec![
            header::AUTHORIZATION,
            header::ACCEPT,
            header::CONTENT_TYPE,
        ])
        .max_age(3600)
}
