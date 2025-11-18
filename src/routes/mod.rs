pub mod auth;
pub mod role;
pub mod user;
use actix_web::web;

pub fn config(cfg: &mut web::ServiceConfig) {
    dotenv::dotenv().ok();

    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set in .env");
    let jwt_secret_clone = jwt_secret.clone();
    cfg.service(
        web::scope("/api")
            .configure(auth::config(jwt_secret_clone))
            .configure(user::config)
            .configure(role::config),
    );
}
