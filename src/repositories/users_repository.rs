use tiberius::Row;

use crate::{entities::users_entity::Users as users, helpers::db_manager as db};

pub async fn read_all() -> anyhow::Result<Vec<users>> {
    let query: Vec<Row> = db::read("SELECT * FROM users", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<users>>();

    Ok(result)
}

pub async fn read_all_by_group_name(group_name: &str) -> anyhow::Result<Vec<users>> {
    let query: Vec<Row> = db::read("SELECT * FROM users WHERE us_group_name = @P1", &[&group_name]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<users>>();

    Ok(result)
}

pub async fn read_by_id(id: i32) -> anyhow::Result<Option<users>> {
    let query: Vec<Row> = db::read("SELECT * FROM users WHERE id = @P1", &[&id]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<users>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn read_last() -> anyhow::Result<Option<users>> {
    let query: Vec<Row> = db::read("SELECT TOP 1 * FROM users ORDER BY id DESC", &[]).await?;

    let result = query
        .into_iter()
        .map(|row: Row| object_mapper(row))
        .collect::<Vec<users>>()
        .into_iter()
        .next();

    Ok(result)
}

pub async fn create(users: users) -> anyhow::Result<u64> {
    let query = db::write(
        "INSERT INTO users (us_name, us_type, us_pass, us_retry_count, us_exp_date, us_active, us_group_name, 
        us_single_login, us_emp_id, us_full_name, us_initial, us_flag1, us_flag2, us_flag3, us_status1, us_status2, 
        us_status3, us_last_login) VALUES (@P1, @P2, @P3, @P4, @P5, @P6, @P7, @P8, @P9, @P10, @P11, @P12, @P13, @P14,
         @P15, @P16, @P17, @P18)",
        &[
            &users.us_name,
            &users.us_type,
            &users.us_pass,
            &users.us_retry_count,
            &users.us_exp_date,
            &users.us_active,
            &users.us_group_name,
            &users.us_single_login,
            &users.us_emp_id,
            &users.us_full_name,
            &users.us_initial,
            &users.us_flag1,
            &users.us_flag2,
            &users.us_flag3,
            &users.us_status1,
            &users.us_status2,
            &users.us_status3,
            &users.us_last_login,
        ]

    )
    .await?;

    let result = query.total();

    Ok(result)
}

pub async fn update(users: users, id: i32) -> anyhow::Result<u64> {
    let query = db::write(
        "UPDATE users SET us_name = @P1, us_type = @P2, us_pass = @P3, us_retry_count = @P4, us_exp_date = @P5, us_active = @P6, us_group_name = @P7, 
        us_single_login = @P8, us_emp_id = @P9, us_full_name = @P10, us_initial = @P11, us_flag1 = @P12, us_flag2 = @P13, us_flag3 = @P14,
         us_status1 = @P15, us_status2 = @P16, us_status3 = @P17, us_last_login = @P18 WHERE id = @P19",
        &[
            &users.us_name,
            &users.us_type,
            &users.us_pass,
            &users.us_retry_count,
            &users.us_exp_date,
            &users.us_active,
            &users.us_group_name,
            &users.us_single_login,
            &users.us_emp_id,
            &users.us_full_name,
            &users.us_initial,
            &users.us_flag1,
            &users.us_flag2,
            &users.us_flag3,
            &users.us_status1,
            &users.us_status2,
            &users.us_status3,
            &users.us_last_login,
            &id
        ]

    )
    .await?;
    let result = query.total();

    Ok(result)
}

pub async fn delete(id: i32) -> anyhow::Result<u64> {
    let query = db::write("DELETE FROM users WHERE id = @P1", &[&id]).await?;

    let result = query.total();

    Ok(result)
}

fn object_mapper(row: Row) -> users {
    users {
        us_name: row.get("us_name").unwrap_or("").to_string(),
        us_type: row.get("us_type"),
        us_pass: row.get("us_pass").map(|s: &str| s.to_string()),
        us_retry_count: row.get("us_retry_count"),
        us_exp_date: row.get("us_exp_date"),
        us_active: row.get("us_active").unwrap_or(false),
        us_group_name: row.get("us_group_name").map(|s: &str| s.to_string()),
        us_single_login: row.get("us_single_login").unwrap_or(false),
        us_emp_id: row.get("us_emp_id").map(|s: &str| s.to_string()),
        us_full_name: row.get("us_full_name").map(|s: &str| s.to_string()),
        us_initial: row.get("us_initial").map(|s: &str| s.to_string()),
        us_flag1: row.get("us_flag1"),
        us_flag2: row.get("us_flag2"),
        us_flag3: row.get("us_flag3"),
        us_status1: row.get("us_status1"),
        us_status2: row.get("us_status2"),
        us_status3: row.get("us_status3"),
        us_last_login: row.get("us_last_login"),
    }
}


