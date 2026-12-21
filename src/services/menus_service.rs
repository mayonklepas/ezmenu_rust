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

pub async fn read_by_id(mn_name: &str, mn_sec: u8) -> anyhow::Result<menus> {
    let result = repo::read_by_id(mn_name, mn_sec)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(result)
}

pub async fn create(menus: menus) -> anyhow::Result<menus> {
    let result = repo::create(&menus).await?;
    let data = repo::read_by_id(
        &menus.mn_name.unwrap_or_default(),
        menus.mn_seq.unwrap_or_default(),
    )
    .await?
    .unwrap();
    return Ok(data);
}

pub async fn update(menus: menus, mn_name: &str, mn_sec: u8) -> anyhow::Result<menus> {
    repo::update(&menus, mn_name, mn_sec).await?;
    let data = repo::read_by_id(mn_name, mn_sec)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(data)
}

pub async fn set_access_menu_to_group(
    us_group_name: &str,
    mn_name: &str,
    mn_seq: i32,
) -> anyhow::Result<()> {
    let result =
        link_repo::update_type_by_name_and_sec_and_us_name(us_group_name, mn_name, mn_seq, 1)
            .await?;
    Ok(())
}

pub async fn unset_access_menu_to_group(
    us_group_name: &str,
    mn_name: &str,
    mn_seq: i32,
) -> anyhow::Result<()> {
    let result =
        link_repo::update_type_by_name_and_sec_and_us_name(us_group_name, mn_name, mn_seq, 0)
            .await?;
    Ok(())
}

pub async fn delete(mn_name: &str, mn_sec: u8) -> anyhow::Result<menus> {
    let data = repo::read_by_id(mn_name, mn_sec)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    repo::delete(mn_name, mn_sec).await?;
    Ok(data)
}
