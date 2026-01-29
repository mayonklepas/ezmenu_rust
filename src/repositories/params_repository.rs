use tiberius::Row;

use crate::{entities::params_entity::Params as params, helpers::db_manager as db};

pub async fn read_all() -> anyhow::Result<Vec<params>> {
    let query: Vec<Row> = db::read("SELECT * FROM params", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<params>>();

    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<Option<params>> {
    let query: Vec<Row> = db::read("SELECT * FROM params WHERE para_id = @P1", &[&id]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<params>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_by_key(para_data1: &str) -> anyhow::Result<Option<params>> {
    let query: Vec<Row> = db::read("SELECT * FROM params WHERE para_data1 = @P1", &[&para_data1]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<params>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_last() -> anyhow::Result<Option<params>> {
    let query: Vec<Row> = db::read("SELECT TOP 1 * FROM params ORDER BY para_id DESC", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<params>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn create(params: params) -> anyhow::Result<u64> {
    let query = db::write(
        "INSERT INTO params (para_id, para_data1, para_data2) VALUES (@P1, @P2, @P3)",
        &[
            &params.para_id,
            &params.para_data1,
            &params.para_data2,
        ]
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn update(params: params, id: i32) -> anyhow::Result<u64> {
    let query = db::write(
        "UPDATE params SET para_data1 = @P1, para_data2 = @P2 WHERE para_id = @P3",
        &[
            &params.para_data1,
            &params.para_data2,
            &id
        ]
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn delete(id: i32) -> anyhow::Result<u64> {
    let query = db::write("DELETE FROM params WHERE para_id = @P1", &[&id]).await?;

    let result = query.total();

    Ok(result)
}

fn object_mapper(row: Row) -> params {
    params {
        para_id: row.get("para_id").unwrap_or(0),
        para_data1: row.get("para_data1").map(|s: &str| s.to_string()),
        para_data2: row.get("para_data2").map(|s: &str| s.to_string()),
    }
}
