use crate::entities::dto::group_permission_detail::GroupPermissionDetail;
use crate::repositories::menus_repository as menu_repo;
use crate::{entities::links_entity::Links as links, repositories::links_repository as repo};
use anyhow::{Ok, anyhow};

pub async fn read_all() -> anyhow::Result<Vec<links>> {
    let result = repo::read_all().await?;
    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<links> {
    let result = repo::read_by_id(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(result)
}

pub async fn create(links: links) -> anyhow::Result<links> {
    repo::create(&links).await?;
    let result = repo::read_by_id(links.id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(result)
}

pub async fn update(links: links, id: i32) -> anyhow::Result<links> {
    repo::update(&links, id).await?;
    let data = repo::read_by_id(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(data)
}

pub async fn delete(id: i32) -> anyhow::Result<links> {
    let data = repo::read_by_id(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    repo::delete(id).await?;
    Ok(data)
}

pub async fn read_all_group_by_name(
    group_name: &str,
) -> anyhow::Result<Vec<GroupPermissionDetail>> {
    let ls_menu = menu_repo::read_all().await?;
    let ls_link = repo::read_all_by_lk_us_name(group_name).await?;
    let mut result: Vec<GroupPermissionDetail> = Vec::new();
    for menu in ls_menu {
        let mn = menu.mn_name.as_ref();
        let ms = menu.mn_seq.as_ref();
        let link = ls_link
            .iter()
            .filter(|d| {
                let lmn = d.lk_mn_name.as_ref();
                let lms = d.lk_mn_seq.and_then(|d| u8::try_from(d).ok());
                (mn == lmn && ms == lms.as_ref())
            })
            .next();
        if (link.is_some()) {
            result.push(GroupPermissionDetail {
                lk_id: link.unwrap().id,
                mn_name: menu.mn_name.unwrap_or_default(),
                mn_seq: menu.mn_seq.unwrap_or_default(),
                mn_desc: menu.mn_desc.unwrap_or_default(),
                mn_func: menu.mn_func.unwrap_or_default(),
                mn_exec_file: menu.mn_exec_file.unwrap_or_default(),
                can_access: "".to_string(),
            })
        }
    }
    Ok(result)
}
