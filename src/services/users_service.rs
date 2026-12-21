use crate::entities::users_entity::Users;
use crate::{entities::users_entity::Users as users, repositories::users_repository as repo};
use anyhow::{Ok, anyhow};
use log::error;

pub async fn read_all() -> anyhow::Result<Vec<users>> {
    let result = repo::read_all().await?;
    Ok(result)
}

pub async fn read_by_name(us_name: &str) -> anyhow::Result<users> {
    let data = repo::read_by_name(&us_name)
        .await?
        .ok_or_else(|| anyhow!("404"))?;

    Ok(data)
}

pub async fn create(users: users) -> anyhow::Result<users> {
    repo::create(&users).await?;
    let data_by_name = repo::read_by_name(&users.us_name)
        .await?
        .ok_or_else(|| anyhow!("404"))?;
    Ok(data_by_name)
}

pub async fn update(users: users, us_name: &str) -> anyhow::Result<users> {
    repo::update(&users, us_name).await?;
    let result = repo::read_by_name(us_name)
        .await?
        .ok_or_else(|| anyhow!("404"))?;
    Ok(result)
}

pub async fn delete(us_name: &str) -> anyhow::Result<users> {
    let data = repo::read_by_name(us_name)
        .await?
        .ok_or_else(|| anyhow!("404"))?;
    repo::delete(us_name).await?;
    Ok(data)
}
