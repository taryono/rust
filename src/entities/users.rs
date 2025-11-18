use crate::entities::roles;
use crate::entities::roles::RoleResponse;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(unique)]
    pub email: String,
    pub username: String,
    pub name: String,
    pub password: String,
    pub is_verified: bool,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::role_users::Entity")]
    RoleUsers,
}

impl Related<super::role_users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::RoleUsers.def()
    }
}

// Many-to-many relation dengan roles melalui role_users
impl Related<super::roles::Entity> for Entity {
    fn to() -> RelationDef {
        super::role_users::Relation::Roles.def()
    }

    fn via() -> Option<RelationDef> {
        Some(super::role_users::Relation::Users.def().rev())
    }
}

impl ActiveModelBehavior for ActiveModel {}

// DTO untuk Response (tanpa password)
#[derive(Serialize)]
pub struct UserResponse {
    pub id: i32,
    pub name: String,
    pub username: String,
    pub email: String,
    pub is_verified: bool,
}

impl From<Model> for UserResponse {
    fn from(user: Model) -> Self {
        Self {
            id: user.id,
            name: user.name,
            username: user.username,
            email: user.email,
            is_verified: user.is_verified,
        }
    }
}

#[derive(Serialize)]
pub struct UserResponseWithRoles {
    pub id: i32,
    pub name: String,
    pub username: String,
    pub is_verified: bool,
    pub roles: Vec<RoleResponse>,
}
impl From<(Model, Vec<roles::Model>)> for UserResponseWithRoles {
    fn from((user, roles): (Model, Vec<roles::Model>)) -> Self {
        Self {
            id: user.id,
            name: user.name,
            username: user.username,
            is_verified: user.is_verified,
            roles: roles
                .into_iter()
                .map(|u| RoleResponse {
                    id: u.id,
                    name: u.name.clone(),
                    description: u.description.clone(),
                })
                .collect(),
        }
    }
}
