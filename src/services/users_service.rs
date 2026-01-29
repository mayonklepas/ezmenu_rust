use anyhow::Ok;

use crate::{entities::users_entity::Users as users, repositories::users_repository as repo};

pub async fn read_all() -> anyhow::Result<Vec<users>> {
    let result = repo::read_all().await?;
    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<users> {
    let result = repo::read_by_id(id).await;
    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = result.unwrap();

    if data.is_none() {
        return Err(anyhow::anyhow!("404"));
    }

    Ok(data.unwrap())
}

pub async fn read_last() -> anyhow::Result<users> {
    let result = repo::read_last().await;
    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = result.unwrap();

    if data.is_none() {
        return Err(anyhow::anyhow!("404"));
    }

    Ok(data.unwrap())
}

pub async fn create(users: users) -> anyhow::Result<users> {
    let result = repo::create(users).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = repo::read_last().await?.unwrap();
    return Ok(data);
}

pub async fn update(users: users, id: i32) -> anyhow::Result<users> {
    let check_data = read_by_id(id).await;

    if check_data.is_err() {
        return Err(check_data.err().unwrap());
    }

    let result = repo::update(users, id).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = repo::read_by_id(id).await?.unwrap();

    Ok(data)
}

pub async fn delete(id: i32) -> anyhow::Result<users> {
    let check_data = read_by_id(id).await;

    if check_data.is_err() {
        return Err(check_data.err().unwrap());
    }

    let result = repo::delete(id).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = repo::read_by_id(id).await?.unwrap();

    Ok(data)
}
