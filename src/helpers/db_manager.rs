use bb8_tiberius::ConnectionManager;
use tiberius::Row;

pub async fn connect_with_pool() -> anyhow::Result<bb8::Pool<ConnectionManager>> {
    let connection_string = "server=localhost;database=bri_smi_ezcpc;user=sa;password=pass@word1;TrustServerCertificate=true;";
    let connection = ConnectionManager::build(connection_string)?;
    let pool = bb8::Pool::builder()
        .min_idle(20)
        .max_size(100)
        .connection_timeout(std::time::Duration::from_secs(300))
        .build(connection)
        .await?;

    Ok(pool)
}

pub async fn read(query: &str, param: &[&dyn tiberius::ToSql]) -> anyhow::Result<Vec<Row>> {
    let pool = connect_with_pool().await?;
    let mut conn = pool.get().await?;

    let result = conn
        .query(query, param)
        .await?
        .into_results()
        .await?
        .into_iter()
        .flatten()
        .collect::<Vec<Row>>();

    Ok(result)
}

pub async fn write(
    query: &str,
    param: &[&dyn tiberius::ToSql],
) -> anyhow::Result<tiberius::ExecuteResult> {
    let pool = connect_with_pool().await?;
    let mut conn = pool.get().await?;

    let result = conn.execute(query, param).await?;

    Ok(result)
}

pub async fn write_with_return(
    query: &str,
    param: &[&dyn tiberius::ToSql],
) -> anyhow::Result<Option<Row>> {
    let pool = connect_with_pool().await?;
    let mut conn = pool.get().await?;
    let result = conn.query(query, param).await?.into_row().await?;
    Ok(result)
}
