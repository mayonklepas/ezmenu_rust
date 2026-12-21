use std::fmt::format;
use tiberius::Row;

use crate::{entities::menus_entity::Menus as menus, helpers::db_manager as db};

const TABLE_NAME: &str = "menus";

pub async fn read_all() -> anyhow::Result<Vec<menus>> {
    let sql = format!("SELECT * FROM {}", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<menus>>>()?;

    Ok(result)
}

pub async fn read_all_by_username(us_name: &str, mn_name: &str) -> anyhow::Result<Vec<menus>> {
    let sql = format!(
        "SELECT * FROM {} m
        LEFT JOIN links l ON l.lk_mn_name=m.mn_name AND l.lk_mn_seq=m.mn_seq
        LEFT JOIN users u ON l.lk_us_name=u.us_group_name
        WHERE l.lkType=1 AND u.us_name = @P1 AND m.mn_name=@P2",
        TABLE_NAME
    );
    let query: Vec<Row> = db::read(&sql, &[&us_name, &mn_name]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<menus>>>()?;

    Ok(result)
}

pub async fn read_all_by_group_name(us_group_name: &str) -> anyhow::Result<Vec<menus>> {
    let sql = format!(
        "SELECT m FROM {} m
                    LEFT JOIN links l ON l.lk_mn_name=m.mn_name AND l.lk_mn_seq=m.mn_seq
                    WHERE l.lk_us_name=@P1 AND l.lk_type=1 ORDER BY m.mn_name,m.mn_seq",
        TABLE_NAME
    );
    let query: Vec<Row> = db::read(&sql, &[&us_group_name]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<menus>>>()?;

    Ok(result)
}

pub async fn read_all_by_group_profile(
    us_group_name: &str,
    mn_name: &str,
) -> anyhow::Result<Vec<menus>> {
    let sql = format!(
        "SELECT DISTINCT m.mn_name , m.mn_type, m.mn_desc,
        m.mn_exec_file, m.mn_seq FROM {} m JOIN links lk ON lk.lk_mn_name=m.mn_name
        AND lk.lk_mn_seq=m.mn_seq
        WHERE lk.lk_type = 1 AND lk.lk_us_name=@P1 AND m.mn_name=@P2",
        TABLE_NAME
    );
    let query: Vec<Row> = db::read(&sql, &[&us_group_name, &mn_name]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<menus>>>()?;

    Ok(result)
}

pub async fn read_by_id(mn_name: &str, mn_sec: u8) -> anyhow::Result<Option<menus>> {
    let sql = format!(
        "SELECT * FROM {} WHERE mn_name = @P1 AND mn_sec = @P2",
        TABLE_NAME
    );
    let query: Vec<Row> = db::read(&sql, &[&mn_name, &mn_sec]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<menus>>>()?
        .into_iter()
        .next();

    Ok(result)
}

pub async fn create(menus: &menus) -> anyhow::Result<u64> {
    let sql = format!("INSERT INTO {} (pmn_name, mn_seq, mn_type, mn_call_type, mn_desc, mn_exec_file,
    mn_func, mn_param, mn_icon, mn_info) VALUES (@P1, @P2, @P3, @P4, @P5, @P6, @P7, @P8, @P9, @P10)", TABLE_NAME);
    let query = db::write(
        &sql,
        &[
            &menus.mn_name,
            &menus.mn_seq,
            &menus.mn_type,
            &menus.mn_call_type,
            &menus.mn_desc,
            &menus.mn_exec_file,
            &menus.mn_func,
            &menus.mn_param,
            &menus.mn_icon,
            &menus.mn_info,
        ],
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn update(menus: &menus, mn_name: &str, mn_sec: u8) -> anyhow::Result<u64> {
    let sql = format!(
        "UPDATE {} SET  mn_type = @P1, mn_call_type = @P2, mn_desc = @P3,
        mn_exec_file = @P4, mn_func = @P5, mn_param = @P6, mn_icon = @P7,
        mn_info = @P8 WHERE mn_name = @P9 AND mn_sec=@P10",
        TABLE_NAME
    );
    let query = db::write(
        &sql,
        &[
            &menus.mn_type,
            &menus.mn_call_type,
            &menus.mn_desc,
            &menus.mn_exec_file,
            &menus.mn_func,
            &menus.mn_param,
            &menus.mn_icon,
            &menus.mn_info,
            &mn_name,
            &mn_sec,
        ],
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn delete(mn_name: &str, mn_sec: u8) -> anyhow::Result<u64> {
    let sql = format!(
        "DELETE FROM {} WHERE mn_name = @P1 AND mn_sec = @P2",
        TABLE_NAME
    );

    let query = db::write(&sql, &[&mn_name, &mn_name]).await?;
    let result = query.total();
    Ok(result)
}

fn object_mapper(row: Row) -> anyhow::Result<menus> {
    Ok(menus {
        mn_name: row.try_get("mn_name")?.map(str::to_string),
        mn_seq: row.try_get("mn_seq")?,
        mn_type: row.try_get("mn_type")?,
        mn_call_type: row.get("mn_call_type"),
        mn_desc: row.try_get("mn_desc")?.map(str::to_string),
        mn_exec_file: row.try_get("mn_exec_file")?.map(str::to_string),
        mn_func: row.try_get("mn_func")?.map(str::to_string),
        mn_param: row.try_get("mn_param")?.map(str::to_string),
        mn_icon: row.try_get("mn_icon")?.map(str::to_string),
        mn_info: row.try_get("mn_info")?.map(str::to_string),
    })
}
