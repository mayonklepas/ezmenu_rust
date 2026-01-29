use tiberius::Row;

use crate::{entities::links_entity::Links as links, helpers::db_manager as db};

pub async fn read_all() -> anyhow::Result<Vec<links>> {
    let query: Vec<Row> = db::read("SELECT * FROM links", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<links>>();

    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<Option<links>> {
    let query: Vec<Row> = db::read("SELECT * FROM links WHERE id = @P1", &[&id]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<links>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_last() -> anyhow::Result<Option<links>> {
    let query: Vec<Row> = db::read("SELECT TOP 1 * FROM links ORDER BY id DESC", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<links>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_by_name_and_sec_and_us_name(
    lk_mn_name: &str,
    lk_mn_seq: i32,
    lk_us_name: &str,
) -> anyhow::Result<Option<links>> {
    let query: Vec<Row> = db::read("SELECT lk FROM links lk WHERE lk.lk_mn_name=@P1 AND lk.lk_mn_seq=@P2 AND lk.lk_us_name=@P3", 
    &[&lk_mn_name, &lk_mn_seq, &lk_us_name]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<links>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn update_type_by_name_and_sec_and_us_name(
    us_group_name: &str,
    mn_name: &str,
    mn_seq: i32,
    lk_type: i32,
) -> anyhow::Result<u64> {
    let query = db::write(
        "UPDATE links SET lk_type = @P1 WHERE lk_us_name = @P2 AND lk_mn_name = @P3 AND lk_mn_seq = @P4",
        &[&lk_type, &us_group_name, &mn_name, &mn_seq],
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn delete_by_name_and_sec_and_us_name(
    us_group_name: &str,
    mn_name: &str,
    mn_seq: i32,
) -> anyhow::Result<u64> {
    let query = db::write(
        "DELETE FROM links WHERE lk_us_name = @P1 AND lk_mn_name = @P2 AND lk_mn_seq = @P3",
        &[&us_group_name, &mn_name, &mn_seq],
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn create(links: links) -> anyhow::Result<u64> {
    let query = db::write(
        "INSERT INTO links (id, lk_us_name, lk_mn_name, lk_mn_seq, lk_type) VALUES (@P1, @P2, @P3, @P4, @P5)",
        &[
            &links.id,
            &links.lk_us_name,
            &links.lk_mn_name,
            &links.lk_mn_seq,
            &links.lk_type,
        ]
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn update(links: links, id: i32) -> anyhow::Result<u64> {
    let query = db::write(
        "UPDATE links SET lk_us_name = @P1, lk_mn_name = @P2, lk_mn_seq = @P3, lk_type = @P4 WHERE id = @P5",
        &[
            &links.lk_us_name,
            &links.lk_mn_name,
            &links.lk_mn_seq,
            &links.lk_type,
            &id
        ]
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn delete(id: i32) -> anyhow::Result<u64> {
    let query = db::write("DELETE FROM links WHERE id = @P1", &[&id]).await?;

    let result = query.total();

    Ok(result)
}

fn object_mapper(row: Row) -> links {
    links {
        id: row.get("id"),
        lk_us_name: row.get("lk_us_name").unwrap_or("").to_string(),
        lk_mn_name: row.get("lk_mn_name").unwrap_or("").to_string(),
        lk_mn_seq: row.get("lk_mn_seq").unwrap_or(0),
        lk_type: row.get("lk_type"),
    }
}
