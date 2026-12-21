use crate::entities::users_entity::Users;
use crate::helpers::crypto_fun::aes_gcm_decrypt as dec;
use crate::helpers::crypto_fun::aes_gcm_encypt as enc;
use crate::{entities::users_entity::Users as users, helpers::db_manager as db};
use anyhow::anyhow;
use tiberius::Row;

const TABLE_NAME: &str = "users_alt";

pub async fn read_all() -> anyhow::Result<Vec<users>> {
    let sql = format!("SELECT * FROM {}", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<users>>>()?;
    Ok(result)
}

pub async fn read_all_by_group_name(group_name: &str) -> anyhow::Result<Vec<users>> {
    let sql = format!("SELECT * FROM {} WHERE us_group_name = @P1", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<users>>>()?;

    Ok(result)
}

pub async fn read_by_name(us_name: &str) -> anyhow::Result<Option<users>> {
    let sql = format!("SELECT * FROM {} WHERE us_name = @P1", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[&us_name]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<users>>>()?
        .into_iter()
        .next();
    Ok(result)
}

pub async fn read_last() -> anyhow::Result<Option<users>> {
    let sql = format!("SELECT TOP 1 * FROM {} ORDER BY id DESC", TABLE_NAME);
    let query: Vec<Row> = db::read(&sql, &[]).await?;
    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row).map_err(|e| anyhow::anyhow!("{}", e)))
        .collect::<anyhow::Result<Vec<users>>>()?
        .into_iter()
        .next();

    Ok(result)
}

pub async fn create(users: &users) -> anyhow::Result<u64> {
    let us_name = enc(&users.us_name)?;
    let us_pass = enc(&users.us_pass.as_deref().unwrap_or_default())?;
    let us_group_name = enc(&users.us_group_name.as_deref().unwrap_or_default())?;
    let us_emp_id = enc(&users.us_emp_id.as_deref().unwrap_or_default())?;
    let us_full_name = enc(&users.us_full_name.as_deref().unwrap_or_default())?;
    let us_initial = enc(&users.us_initial.as_deref().unwrap_or_default())?;
    let sql = format!("INSERT INTO {} (us_name, us_type, us_pass, us_retry_count, us_exp_date, us_active, us_group_name,
        us_single_login, us_emp_id, us_full_name, us_initial, us_flag1, us_flag2, us_flag3, us_status1, us_status2,
        us_status3, us_last_login) VALUES (@P1, @P2, @P3, @P4, @P5, @P6, @P7, @P8, @P9, @P10, @P11, @P12, @P13, @P14,
         @P15, @P16, @P17, @P18)", TABLE_NAME);
    let query = db::write(
        &sql,
        &[
            &us_name,
            &users.us_type,
            &us_pass,
            &users.us_retry_count,
            &users.us_exp_date,
            &users.us_active,
            &us_group_name,
            &users.us_single_login,
            &us_emp_id,
            &us_full_name,
            &us_initial,
            &users.us_flag1,
            &users.us_flag2,
            &users.us_flag3,
            &users.us_status1,
            &users.us_status2,
            &users.us_status3,
            &users.us_last_login,
        ],
    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn update(users: &users, us_name: &str) -> anyhow::Result<u64> {
    let us_name_param = enc(us_name)?;
    let us_name_data = enc(&users.us_name)?;
    let us_pass = enc(&users.us_pass.as_deref().unwrap_or_default())?;
    let us_group_name = enc(&users.us_group_name.as_deref().unwrap_or_default())?;
    let us_emp_id = enc(&users.us_emp_id.as_deref().unwrap_or_default())?;
    let us_full_name = enc(&users.us_full_name.as_deref().unwrap_or_default())?;
    let us_initial = enc(&users.us_initial.as_deref().unwrap_or_default())?;
    let sql=format!("UPDATE {} SET us_name = @P1, us_type = @P2, us_retry_count = @P4, us_exp_date = @P5, us_active = @P6, us_group_name = @P7,
        us_single_login = @P8, us_emp_id = @P9, us_full_name = @P10, us_initial = @P11, us_flag1 = @P12, us_flag2 = @P13, us_flag3 = @P14,
         us_status1 = @P15, us_status2 = @P16, us_status3 = @P17, us_last_login = @P18 WHERE id = @P19", TABLE_NAME);
    let query = db::write(
        &sql,
        &[
            &us_name_data,
            &users.us_type,
            &us_pass,
            &users.us_retry_count,
            &users.us_exp_date,
            &users.us_active,
            &us_group_name,
            &users.us_single_login,
            &us_emp_id,
            &us_full_name,
            &us_initial,
            &users.us_flag1,
            &users.us_flag2,
            &users.us_flag3,
            &users.us_status1,
            &users.us_status2,
            &users.us_status3,
            &users.us_last_login,
            &us_name_param,
        ],
    )
    .await?;
    let result = query.total();

    Ok(result)
}

pub async fn delete(us_name: &str) -> anyhow::Result<u64> {
    let us_name_param = enc(us_name)?;
    let sql = format!("DELETE FROM {} WHERE us_name = @P1", TABLE_NAME);
    let query = db::write(&sql, &[&us_name_param]).await?;
    let result = query.total();
    Ok(result)
}

fn object_mapper(row: Row) -> anyhow::Result<Users> {
    Ok(users {
        us_name: dec(row.try_get("us_name")?.unwrap_or_default())?,
        us_type: row.try_get("us_type")?,
        us_pass: Some(dec(row.try_get("us_pass")?.unwrap_or_default())?),
        us_retry_count: row.try_get("us_retry_count")?,
        us_exp_date: row.try_get("us_exp_date")?,
        us_active: row.try_get("us_active")?,
        us_group_name: Some(dec(row.try_get("us_group_name")?.unwrap_or_default())?),
        us_single_login: row.try_get("us_single_login")?,
        us_emp_id: Some(dec(row.try_get("us_emp_id")?.unwrap_or_default())?),
        us_full_name: Some(dec(row.try_get("us_full_name")?.unwrap_or_default())?),
        us_initial: Some(dec(row.try_get("us_initial")?.unwrap_or_default())?),
        us_flag1: row.try_get("us_flag1")?,
        us_flag2: row.try_get("us_flag2")?,
        us_flag3: row.try_get("us_flag3")?,
        us_status1: row.try_get("us_status1")?,
        us_status2: row.try_get("us_status2")?,
        us_status3: row.try_get("us_status3")?,
        us_last_login: row.try_get("us_last_login")?,
    })
}
