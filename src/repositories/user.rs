use crate::entities::{RoleUsersEntity, RolesEntity, UsersEntity, role_users, roles, users};
use sea_orm::*;

pub struct UserRepository;

impl UserRepository {
    pub async fn create(
        db: &DatabaseConnection,
        email: String,
        name: String,
        username: String,
        password: String,
    ) -> Result<users::Model, DbErr> {
        let now = chrono::Utc::now().into();

        let user = users::ActiveModel {
            email: Set(email),
            name: Set(name),
            username: Set(username),
            password: Set(password),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };

        user.insert(db).await
    }

    pub async fn find_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<users::Model>, DbErr> {
        UsersEntity::find_by_id(id).one(db).await
    }

    pub async fn find_by_email(
        db: &DatabaseConnection,
        email: &str,
    ) -> Result<Option<users::Model>, DbErr> {
        UsersEntity::find()
            .filter(users::Column::Email.eq(email))
            .one(db)
            .await
    }

    pub async fn find_all(
        db: &DatabaseConnection,
        page: u64,
        per_page: u64,
    ) -> Result<Vec<users::Model>, DbErr> {
        UsersEntity::find()
            .paginate(db, per_page)
            .fetch_page(page)
            .await
    }

    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        email: Option<String>,
        name: Option<String>,
        username: Option<String>,
        password: Option<String>,
    ) -> Result<users::Model, DbErr> {
        let user = UsersEntity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(DbErr::RecordNotFound("User not found".to_string()))?;

        let mut user: users::ActiveModel = user.into();

        if let Some(email) = email {
            user.email = Set(email);
        }
        if let Some(name) = name {
            user.name = Set(name);
        }

        if let Some(username) = username {
            user.username = Set(username);
        }
        if let Some(password) = password {
            user.password = Set(password);
        }
        user.updated_at = Set(chrono::Utc::now().into());

        user.update(db).await
    }

    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<DeleteResult, DbErr> {
        UsersEntity::delete_by_id(id).exec(db).await
    }

    pub async fn get_user_roles(
        db: &DatabaseConnection,
        user_id: i32,
    ) -> Result<Vec<roles::Model>, DbErr> {
        let user = UsersEntity::find_by_id(user_id)
            .one(db)
            .await?
            .ok_or(DbErr::RecordNotFound("User not found".to_string()))?;

        user.find_related(RolesEntity).all(db).await
    }

    pub async fn user_has_role(
        db: &DatabaseConnection,
        user_id: i32,
        role_name: &str,
    ) -> Result<bool, DbErr> {
        let count = RoleUsersEntity::find()
            .inner_join(RolesEntity)
            .filter(role_users::Column::UserId.eq(user_id))
            .filter(roles::Column::Name.eq(role_name))
            .count(db)
            .await?;

        Ok(count > 0)
    }

    pub async fn assign_role(
        db: &DatabaseConnection,
        user_id: i32,
        role_id: i32,
    ) -> Result<role_users::Model, DbErr> {
        let now = chrono::Utc::now().into();

        let role_user = role_users::ActiveModel {
            user_id: Set(user_id),
            role_id: Set(role_id),
            created_at: Set(now),
            ..Default::default()
        };

        role_user.insert(db).await
    }

    pub async fn remove_role(
        db: &DatabaseConnection,
        user_id: i32,
        role_id: i32,
    ) -> Result<DeleteResult, DbErr> {
        RoleUsersEntity::delete_many()
            .filter(role_users::Column::UserId.eq(user_id))
            .filter(role_users::Column::RoleId.eq(role_id))
            .exec(db)
            .await
    }

    pub async fn verify_email(
        db: &DatabaseConnection,
        user_id: i32,
    ) -> Result<users::Model, DbErr> {
        let user = UsersEntity::find_by_id(user_id)
            .one(db)
            .await?
            .ok_or(DbErr::RecordNotFound("User not found".to_string()))?;

        let mut user: users::ActiveModel = user.into();
        user.is_verified = Set(true);
        user.updated_at = Set(chrono::Utc::now().into());

        user.update(db).await
    }
}
