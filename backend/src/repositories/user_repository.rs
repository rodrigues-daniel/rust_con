use sqlx::PgPool;
use sqlx::Error;
use uuid::Uuid;
use crate::models::user::User;
use crate::dto::user_dto::{CreateUserDto, UpdateUserDto};
use crate::errors::app_errors::AppError;

pub struct UserRepository;

impl UserRepository {
    pub async fn create(pool: &PgPool, dto: CreateUserDto) -> Result<User, AppError> {
        let user = sqlx::query_as(
            "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING *"
        )
            .bind(&dto.name)
            .bind(&dto.email)
            .fetch_one(pool)
            .await?;

        Ok(user)
    }

    pub async fn find_all(pool: &PgPool) -> Result<Vec<User>, Error> {
        let users = sqlx::query_as("SELECT * FROM users ORDER BY created_at DESC")
            .fetch_all(pool)
            .await?;

        Ok(users)
    }

    pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<User, Error> {
        let user = sqlx::query_as("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_one(pool)
            .await?;

        Ok(user)
    }

    pub async fn update(pool: &PgPool, id: Uuid, dto: UpdateUserDto) -> Result<User, Error> {
        let mut query = String::from("UPDATE users SET updated_at = NOW()");
        let mut params: Vec<String> = vec![];

        if let Some(name) = &dto.name {
            params.push(format!("name = '{}'", name));
        }
        if let Some(email) = &dto.email {
            params.push(format!("email = '{}'", email));
        }

        if !params.is_empty() {
            query.push_str(&format!(", {}", params.join(", ")));
        }

        query.push_str(&format!(" WHERE id = '{}' RETURNING *", id));

        let user = sqlx::query_as(&query)
            .fetch_one(pool)
            .await?;

        Ok(user)
    }

    pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), Error> {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(pool)
            .await?;

        Ok(())
    }
}
