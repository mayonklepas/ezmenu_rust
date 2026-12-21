use anyhow::Ok;

use crate::{entities::params_entity::Params as params, repositories::params_repository as repo};

pub async fn read_all() -> anyhow::Result<Vec<params>> {
    let result = repo::read_all().await?;
    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<params> {
    let result = repo::read_by_id(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(result)
}

pub async fn read_by_key(para_data1: &str) -> anyhow::Result<params> {
    let result = repo::read_by_key(para_data1)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(result)
}

pub async fn read_last() -> anyhow::Result<params> {
    let result = repo::read_last()
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(result)
}

pub async fn create(params: params) -> anyhow::Result<params> {
    repo::create(&params).await?;
    let result = repo::read_by_id(params.para_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("400"))?;
    Ok(result)
}

pub async fn update(params: params, id: i32) -> anyhow::Result<params> {
    repo::update(&params, id).await?;
    let data = repo::read_by_id(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(data)
}

pub async fn delete(id: i32) -> anyhow::Result<params> {
    let data = repo::read_by_id(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    repo::delete(id).await?;
    Ok(data)
}
