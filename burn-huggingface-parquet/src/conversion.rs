/* use std::collections::HashMap;

pub struct Statement<'stmt, T> {
    stmt: duckdb::Statement<'stmt>,
    columns: HashMap<String, usize>,
    phantom: std::marker::PhantomData<T>,
}

impl<'stmt, T> Statement<'stmt, T> {
    fn new(stmt: duckdb::Statement<'stmt>) -> Self {
        Self {
            stmt,
            columns: HashMap::new(),
            phantom: std::marker::PhantomData,
        }
    }

    fn prepare(&mut self) -> duckdb::Result<()>
    where
        T: FromDuckDB,
    {
        self.stmt.execute([1, 0])?;
        let columns = T::columns();
        for column in columns {
            // index the column
            let index = self.stmt.column_index(&column)?;
            self.columns.insert(column.to_string(), index);
        }
        Ok(())
    }

    fn get_column_index(&self, column: &str) -> Option<usize> {
        self.columns.get(column).copied()
    }
}

pub struct Row<'stmt, T> {
    stmt: &'stmt Statement<'stmt, T>,
    row: duckdb::Row<'stmt>,
}

impl<'stmt, T> Row<'stmt, T> {
    fn new(stmt: &'stmt Statement<'stmt, T>) -> Self {
        Self {
            stmt,
            row: stmt.stmt.query_row([]).unwrap(),
        }
    }

    pub fn get(&self, column: &str) -> duckdb::Result<T>
    where
        T: FromDuckDB,
    {
        let column_index = self
            .stmt
            .get_column_index(column)
            .ok_or_else(|| duckdb::Error::InvalidColumnName(column.to_string()))?;
    }
}

trait FromDuckDB: Sized {
    fn columns() -> Vec<&'static str>;

    fn from_duckdb(row: &Row<'_, Self>) -> duckdb::Result<Self>;
}

struct CifarTenItem {
    image: [[f32; 28]; 28],
    label: u8,
}

impl FromDuckDB for CifarTenItem {
    fn columns() -> Vec<&'static str> {
        vec!["image", "label"]
    }

    fn from_duckdb(row: &Row) -> duckdb::Result<Self> {
        let image = row
            .get::<Vec<u8>>("image")?
            .into_iter()
            .map(|x| x as f32)
            .collect::<Vec<f32>>();
        let label = row.get::<u8>("label")?;
        Ok(CifarTenItem { image, label })
    }
} */