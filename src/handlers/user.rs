use crate::repositories::UserRepository;
use actix_web::{HttpResponse, Responder, web};
use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub email: String,
    pub name: String,
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    pub email: Option<String>,
    pub name: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Deserialize)]
pub struct AssignRoleRequest {
    pub role_id: i32,
}

#[derive(Serialize)]
pub struct UserResponse {
    pub id: i32,
    pub email: String,
    pub username: String,
}

#[derive(Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

pub async fn create_user(
    db: web::Data<DatabaseConnection>,
    body: web::Json<CreateUserRequest>,
) -> impl Responder {
    // Hash password (gunakan bcrypt di production)
    let password_hash = body.password.clone(); // TODO: bcrypt::hash(&body.password, bcrypt::DEFAULT_COST)

    match UserRepository::create(
        db.get_ref(),
        body.email.clone(),
        body.name.clone(),
        body.username.clone(),
        password_hash,
    )
    .await
    {
        Ok(user) => HttpResponse::Created().json(UserResponse {
            id: user.id,
            email: user.email,
            username: user.username,
        }),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to create user: {}", e)
        })),
    }
}

pub async fn get_user(
    db: web::Data<DatabaseConnection>,
    user_id: web::Path<i32>,
) -> impl Responder {
    match UserRepository::find_by_id(db.get_ref(), *user_id).await {
        Ok(Some(user)) => HttpResponse::Ok().json(UserResponse {
            id: user.id,
            email: user.email,
            username: user.username,
        }),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "User not found"
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get user: {}", e)
        })),
    }
}

pub async fn get_users(
    db: web::Data<DatabaseConnection>,
    query: web::Query<PaginationQuery>,
) -> impl Responder {
    let page = query.page.unwrap_or(0);
    let per_page = query.per_page.unwrap_or(10);

    match UserRepository::find_all(db.get_ref(), page, per_page).await {
        Ok(users) => {
            let users_response: Vec<UserResponse> = users
                .into_iter()
                .map(|user| UserResponse {
                    id: user.id,
                    email: user.email,
                    username: user.username,
                })
                .collect();
            HttpResponse::Ok().json(users_response)
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get users: {}", e)
        })),
    }
}

pub async fn update_user(
    db: web::Data<DatabaseConnection>,
    user_id: web::Path<i32>,
    body: web::Json<UpdateUserRequest>,
) -> impl Responder {
    let password_hash = body.password.as_ref().map(|p| p.clone()); // TODO: bcrypt hash

    match UserRepository::update(
        db.get_ref(),
        *user_id,
        body.email.clone(),
        body.name.clone(),
        body.username.clone(),
        password_hash,
    )
    .await
    {
        Ok(user) => HttpResponse::Ok().json(UserResponse {
            id: user.id,
            email: user.email,
            username: user.username,
        }),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to update user: {}", e)
        })),
    }
}

pub async fn delete_user(
    db: web::Data<DatabaseConnection>,
    user_id: web::Path<i32>,
) -> impl Responder {
    match UserRepository::delete(db.get_ref(), *user_id).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to delete user: {}", e)
        })),
    }
}

pub async fn get_user_roles(
    db: web::Data<DatabaseConnection>,
    user_id: web::Path<i32>,
) -> impl Responder {
    match UserRepository::get_user_roles(db.get_ref(), *user_id).await {
        Ok(roles) => HttpResponse::Ok().json(roles),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to get user roles: {}", e)
        })),
    }
}

pub async fn assign_role_to_user(
    db: web::Data<DatabaseConnection>,
    user_id: web::Path<i32>,
    body: web::Json<AssignRoleRequest>,
) -> impl Responder {
    match UserRepository::assign_role(db.get_ref(), *user_id, body.role_id).await {
        Ok(role_user) => HttpResponse::Created().json(role_user),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to assign role: {}", e)
        })),
    }
}

pub async fn remove_role_from_user(
    db: web::Data<DatabaseConnection>,
    user_id: web::Path<i32>,
    role_id: web::Path<i32>,
) -> impl Responder {
    match UserRepository::remove_role(db.get_ref(), *user_id, *role_id).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to remove role: {}", e)
        })),
    }
}
