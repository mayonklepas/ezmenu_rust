use std::any::Any;
use tiberius::Row;

use crate::{entities::params_entity::Params as params, helpers::db_manager as db};

const TABLE_NAME: &str = "params";

pub async fn read_all() -> anyhow::Result<Vec<params>> {
    let sql = format!("SELECT * FROM {}", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<params>>>()?;

    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<Option<params>> {
    let sql = format!("SELECT * FROM {} WHERE para_id = @P1", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[&id]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<params>>>()?
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_by_key(para_data1: &str) -> anyhow::Result<Option<params>> {
    let sql = format!("SELECT * FROM {} WHERE para_data1 = @P1", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[&para_data1]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<params>>>()?
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_last() -> anyhow::Result<Option<params>> {
    let sql = format!("SELECT TOP 1 * FROM {} ORDER BY para_id DESC", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<params>>>()?
        .into_iter()
        .next();

    Ok(result)
}

pub async fn create(params: &params) -> anyhow::Result<params> {
    let sql = format!(
        "INSERT INTO {} (para_id, para_data1, para_data2)  VALUES (@P1, @P2, @P3)",
        TABLE_NAME
    );
    db::write(
        &sql,
        &[&params.para_id, &params.para_data1, &params.para_data2],
    )
    .await?;
    let result = read_by_id(params.para_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;
    Ok(result)
}

pub async fn update(params: &params, id: i32) -> anyhow::Result<params> {
    let data = read_by_id(id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("404"))?;

    let sql = format!(
        "UPDATE {} SET para_data1 = @P1, para_data2 = @P2 WHERE para_id = @P3",
        TABLE_NAME
    );
    db::write(&sql, &[&params.para_data1, &params.para_data2, &id]).await?;
    Ok(data)
}

pub async fn delete(id: i32) -> anyhow::Result<u64> {
    let sql = format!("DELETE FROM {} WHERE para_id = @P1", TABLE_NAME);
    let query = db::write(&sql, &[&id]).await?;
    let result = query.total();
    Ok(result)
}

fn object_mapper(row: Row) -> anyhow::Result<params> {
    Ok(params {
        para_id: row.try_get("para_id")?.unwrap_or_default(),
        para_data1: row.try_get("para_data1")?.map(str::to_string),
        para_data2: row.try_get("para_data2")?.map(str::to_string),
    })
}
