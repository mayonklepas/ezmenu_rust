use tiberius::Row;

use crate::{entities::menus_entity::Menus as menus, helpers::db_manager as db};

pub async fn read_all() -> anyhow::Result<Vec<menus>> {
    let query: Vec<Row> = db::read("SELECT * FROM menus", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<menus>>();

    Ok(result)
}

pub async fn read_all_by_username(us_name: &str, mn_name: &str) -> anyhow::Result<Vec<menus>> {
    let query: Vec<Row> = db::read(
        "SELECT * FROM menus m 
        LEFT JOIN links l ON l.lk_mn_name=m.mn_name AND l.lk_mn_seq=m.mn_seq 
        LEFT JOIN users u ON l.lk_us_name=u.us_group_name 
        WHERE l.lkType=1 AND u.us_name = @P1 AND m.mn_name=@P2",
        &[&us_name, &mn_name],
    )
    .await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<menus>>();

    Ok(result)
}

pub async fn read_all_by_group_name(us_group_name: &str) -> anyhow::Result<Vec<menus>> {
    let query: Vec<Row> = db::read(
        "SELECT m FROM menus m 
                    LEFT JOIN links l ON l.lk_mn_name=m.mn_name AND l.lk_mn_seq=m.mn_seq 
                    WHERE l.lk_us_name=@P1 AND l.lk_type=1 ORDER BY m.mn_name,m.mn_seq",
        &[&us_group_name],
    )
    .await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<menus>>();

    Ok(result)
}

pub async fn read_all_by_group_profile(
    us_group_name: &str,
    mn_name: &str,
) -> anyhow::Result<Vec<menus>> {
    let query: Vec<Row> = db::read(
        "SELECT DISTINCT m.mn_name , m.mn_type, m.mn_desc, 
        m.mn_exec_file, m.mn_seq FROM menus m JOIN links lk ON lk.lk_mn_name=m.mn_name 
        AND lk.lk_mn_seq=m.mn_seq 
        WHERE lk.lk_type = 1 AND lk.lk_us_name=@P1 AND m.mn_name=@P2",
        &[&us_group_name, &mn_name],
    )
    .await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<menus>>();

    Ok(result)
}

pub async fn read_by_id(pm_name: &str) -> anyhow::Result<Option<menus>> {
    let query: Vec<Row> = db::read("SELECT * FROM menus WHERE pm_name = @P1", &[&pm_name]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<menus>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_last() -> anyhow::Result<Option<menus>> {
    let query: Vec<Row> = db::read("SELECT TOP 1 * FROM menus ORDER BY pm_name DESC", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<menus>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn create(menus: menus) -> anyhow::Result<u64> {
    let query = db::write(
        "INSERT INTO menus (pmn_name, mn_seq, mn_type, mn_call_type, mn_desc, mn_exec_file, mn_func, mn_param, mn_icon, mn_info) VALUES (@P1, @P2, @P3, @P4, @P5, @P6, @P7, @P8, @P9, @P10)",
        &[
            &menus.pmn_name,
            &menus.mn_seq,
            &menus.mn_type,
            &menus.mn_call_type,
            &menus.mn_desc,
            &menus.mn_exec_file,
            &menus.mn_func,
            &menus.mn_param,
            &menus.mn_icon,
            &menus.mn_info
        ]
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn update(menus: menus, pm_name: &str) -> anyhow::Result<u64> {
    let query = db::write(
        "UPDATE menus SET  mn_seq = @P2, mn_type = @P3, mn_call_type = @P4, mn_desc = @P5, 
        mn_exec_file = @P6, mn_func = @P7, mn_param = @P8, mn_icon = @P9, mn_info = @P10 WHERE pm_name = @P11",
        &[
            &menus.mn_seq,
            &menus.mn_type,
            &menus.mn_call_type,
            &menus.mn_desc,
            &menus.mn_exec_file,
            &menus.mn_func,
            &menus.mn_param,
            &menus.mn_icon,
            &menus.mn_info,
            &pm_name
        ]
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn delete(pm_name: &str) -> anyhow::Result<u64> {
    let query = db::write("DELETE FROM menus WHERE pm_name = @P1", &[&pm_name]).await?;

    let result = query.total();

    Ok(result)
}

fn object_mapper(row: Row) -> menus {
    menus {
        pmn_name: row.get("pmn_name").unwrap_or("").to_string(),
        mn_seq: row.get("mn_seq").unwrap_or(0),
        mn_type: row.get("mn_type"),
        mn_call_type: row.get("mn_call_type"),
        mn_desc: row.get("mn_desc").map(|s: &str| s.to_string()),
        mn_exec_file: row.get("mn_exec_file").map(|s: &str| s.to_string()),
        mn_func: row.get("mn_func").map(|s: &str| s.to_string()),
        mn_param: row.get("mn_param").map(|s: &str| s.to_string()),
        mn_icon: row.get("mn_icon").map(|s: &str| s.to_string()),
        mn_info: row.get("mn_info").map(|s: &str| s.to_string()),
    }
}
