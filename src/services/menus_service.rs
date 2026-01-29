use std::result;

use anyhow::Ok;

use crate::{
    entities::menus_entity::Menus as menus, repositories::links_repository as link_repo,
    repositories::menus_repository as repo,
};

pub async fn read_all() -> anyhow::Result<Vec<menus>> {
    let result = repo::read_all().await?;
    Ok(result)
}

pub async fn read_by_id(pm_name: &str) -> anyhow::Result<menus> {
    let result = repo::read_by_id(pm_name).await;
    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = result.unwrap();

    if data.is_none() {
        return Err(anyhow::anyhow!("404"));
    }

    Ok(data.unwrap())
}

pub async fn read_last() -> anyhow::Result<menus> {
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

pub async fn create(menus: menus) -> anyhow::Result<menus> {
    let result = repo::create(menus).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = repo::read_last().await?.unwrap();
    return Ok(data);
}

pub async fn update(menus: menus, pm_name: &str) -> anyhow::Result<menus> {
    let check_data = read_by_id(pm_name).await;

    if check_data.is_err() {
        return Err(check_data.err().unwrap());
    }

    let result = repo::update(menus, pm_name).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = repo::read_by_id(pm_name).await?.unwrap();

    Ok(data)
}

pub async fn set_access_menu_to_group(
    us_group_name: &str,
    mn_name: &str,
    mn_seq: i32,
) -> anyhow::Result<()> {
    let result =
        link_repo::update_type_by_name_and_sec_and_us_name(us_group_name, mn_name, mn_seq, 1).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    Ok(())
}

pub async fn unset_access_menu_to_group(
    us_group_name: &str,
    mn_name: &str,
    mn_seq: i32,
) -> anyhow::Result<()> {
    let result =
        link_repo::update_type_by_name_and_sec_and_us_name(us_group_name, mn_name, mn_seq, 0).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    Ok(())
}

pub async fn delete(pm_name: &str) -> anyhow::Result<menus> {
    let check_data = read_by_id(pm_name).await;

    if check_data.is_err() {
        return Err(check_data.err().unwrap());
    }

    let result = repo::delete(pm_name).await;

    if result.is_err() {
        return Err(result.err().unwrap());
    }

    let data = repo::read_by_id(pm_name).await?.unwrap();

    Ok(data)
}
