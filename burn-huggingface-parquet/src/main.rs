#![recursion_limit = "256"]
#![feature(trace_macros)]

mod croissant_sophia;
mod download;
//mod jsonld_croissant;
mod branded_types;
mod datatypes;
mod feature;
mod repo;
mod single_line_error;

use std::sync::Arc;

use globset::Glob;
use hf_hub::Repo;

use crate::repo::{DatasetInfo, Format, RepoInfo};

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let api = hf_hub::api::tokio::ApiBuilder::new().build().unwrap();
        let api = Arc::new(api);

        let repo = Repo::new(
            "fka/awesome-chatgpt-prompts".to_owned(),
            hf_hub::RepoType::Dataset,
        );

        let res = api.repo(repo).info_request().send().await.unwrap();
        let repo_info: RepoInfo = res.json().await.unwrap();

        let format = Format::from_array(&repo_info.tags);
        if let Some(format) = format {
            println!("format: {}", format);
        }

        let mut pattern_builder = globset::GlobSetBuilder::new();
        pattern_builder.add(Glob::new("**/*.parquet").unwrap());
        pattern_builder.add(Glob::new("**/*.csv").unwrap());
        let pattern = pattern_builder.build().unwrap();
    });

    /* let buffer_size = 500;
    let mut index = 0;
    let mut stmt = connection
        .prepare("SELECT bytes FROM train LIMIT ? OFFSET ?")
        .unwrap();
    stmt.execute([1, 0]).unwrap();
    let bytes_index = stmt.column_index("bytes").unwrap();
    loop {
        let rows = stmt
            .query_map([buffer_size, index], |row| row.get::<_, Vec<u8>>("bytes"))
            .unwrap()
            .count();
        assert_eq!(rows, stmt.row_count());
        index += rows;
        println!("Fetched {} rows", rows);
        if rows == 0 {
            break;
        }
    }
    println!("Index {} reached", index); */
}
