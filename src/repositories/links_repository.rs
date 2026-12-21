use tiberius::Row;

use crate::helpers::crypto_fun::aes_gcm_decrypt as dec;
use crate::helpers::crypto_fun::aes_gcm_encypt as enc;
use crate::{entities::links_entity::Links as links, helpers::db_manager as db};

const TABLE_NAME: &str = "links_alt";

pub async fn read_all() -> anyhow::Result<Vec<links>> {
    let sql = format!("SELECT * FROM {}", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<links>>>()?;

    Ok(result)
}

pub async fn read_all_by_lk_us_name(lk_us_name: &str) -> anyhow::Result<Vec<links>> {
    let group_name_enc = enc(lk_us_name).unwrap_or_default();
    let sql = format!("SELECT * FROM {} WHERE lk_us_name=@P1", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[&group_name_enc]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<links>>>()?;

    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<Option<links>> {
    let sql = format!("SELECT * FROM {} WHERE id = @P1", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[&id]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<links>>>()?
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_by_name_and_sec_and_us_name(
    lk_mn_name: &str,
    lk_mn_seq: i32,
    lk_us_name: &str,
) -> anyhow::Result<Option<links>> {
    let sql = format!(
        "SELECT * FROM {} WHERE lk_mn_name=@P1 AND lk_mn_seq=@P2 AND lk_us_name=@P3",
        TABLE_NAME
    );
    let query: Vec<Row> = db::read(&sql, &[&lk_mn_name, &lk_mn_seq, &lk_us_name]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<links>>>()?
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
    let sql = format!(
        "UPDATE {} SET lk_type = @P1 WHERE lk_us_name = @P2 AND lk_mn_name = @P3 AND lk_mn_seq = @P4",
        TABLE_NAME
    );
    let query = db::write(&sql, &[&lk_type, &us_group_name, &mn_name, &mn_seq]).await?;

    let result = query.total();

    Ok(result)
}

pub async fn delete_by_name_and_sec_and_us_name(
    us_group_name: &str,
    mn_name: &str,
    mn_seq: i32,
) -> anyhow::Result<u64> {
    let sql = format!(
        "DELETE FROM {} WHERE lk_us_name = @P1 AND lk_mn_name = @P2 AND lk_mn_seq = @P3",
        TABLE_NAME
    );
    let query = db::write(&sql, &[&us_group_name, &mn_name, &mn_seq]).await?;

    let result = query.total();

    Ok(result)
}

pub async fn create(links: &links) -> anyhow::Result<u64> {
    let lk_us_name = enc(&links.lk_us_name.as_deref().unwrap_or_default())?;
    let sql = format!(
        "INSERT INTO {} (id, lk_us_name, lk_mn_name, lk_mn_seq, lk_type) VALUES (@P1, @P2, @P3, @P4, @P5)",
        TABLE_NAME
    );
    let query = db::write(
        &sql,
        &[
            &links.id,
            &lk_us_name,
            &links.lk_mn_name,
            &links.lk_mn_seq,
            &links.lk_type,
        ],
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn update(links: &links, id: i32) -> anyhow::Result<u64> {
    let lk_us_name = enc(&links.lk_us_name.as_deref().unwrap_or_default())?;
    let sql = format!(
        "UPDATE {} SET lk_us_name = @P1, lk_mn_name = @P2, lk_mn_seq = @P3, lk_type = @P4 WHERE id = @P5",
        TABLE_NAME
    );
    let query = db::write(
        &sql,
        &[
            &lk_us_name,
            &links.lk_mn_name,
            &links.lk_mn_seq,
            &links.lk_type,
            &id,
        ],
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn delete(id: i32) -> anyhow::Result<u64> {
    let sql = format!("DELETE FROM {} WHERE id = @P1", TABLE_NAME);
    let query = db::write(&sql, &[&id]).await?;
    let result = query.total();
    Ok(result)
}

fn object_mapper(row: Row) -> anyhow::Result<links> {
    Ok(links {
        id: row.try_get("id")?.unwrap_or_default(),
        lk_us_name: Some(dec(row.try_get("lk_us_name")?.unwrap_or_default())?),
        lk_mn_name: row.try_get("lk_mn_name")?.map(str::to_string),
        lk_mn_seq: row.try_get("lk_mn_seq")?,
        lk_type: row.try_get("lk_type")?,
    })
}
