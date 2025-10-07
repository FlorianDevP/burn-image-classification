use serde::{Deserialize, Serialize};
use serde_json::Number;

use crate::datatypes::{Datatype, PrimitiveDatatype};
use crate::feature::Feature;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConfigSplit {
    pub split: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum DataFiles {
    Array(Vec<ConfigSplit>),
    String(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub config_name: String,
    pub data_files: DataFiles,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Configs {
    String(String),
    Array(Vec<Config>),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DatasetSplit {
    pub name: String,
    pub num_bytes: Number,
    pub num_examples: Number,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DatasetInfoObj {
    pub config_name: Option<String>,
    pub download_size: Option<Number>,
    pub dataset_size: Option<Number>,
    pub features: Option<Vec<Feature>>,
    pub splits: Option<Vec<DatasetSplit>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum DatasetInfo {
    Array(Vec<DatasetInfoObj>),
    Object(DatasetInfoObj),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CardData {
    pub dataset_info: Option<DatasetInfo>,
    pub configs: Option<Configs>,
}

/// Siblings are simplified file descriptions of remote files on the hub
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Siblings {
    /// The path within the repo.
    pub rfilename: String,
}

/// The description of the repo given by the hub
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RepoInfo {
    //_id: String,
    /// Id of the repository (author/repo)
    pub id: String,
    /// Author of the repo
    pub author: String,
    /// The commit sha of the repo.
    pub sha: String,

    /// Tags of the repo
    pub tags: Vec<String>,

    /// See [`CardData`]
    #[serde(rename = "cardData", skip_serializing_if = "Option::is_none")]
    pub card_data: Option<CardData>,

    /// See [`Siblings`]
    pub siblings: Vec<Siblings>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Format {
    Parquet,
    Csv,
    Json,
    Other(String),
}

impl From<&str> for Format {
    fn from(value: &str) -> Self {
        match value {
            "parquet" => Format::Parquet,
            "csv" => Format::Csv,
            "json" => Format::Json,
            _ => Format::Other(value.to_string()),
        }
    }
}

impl core::fmt::Display for Format {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let value = match self {
            Format::Parquet => "parquet",
            Format::Csv => "csv",
            Format::Json => "json",
            Format::Other(value) => value,
        };
        write!(f, "{}", value)
    }
}

impl Format {
    pub fn from_array(value: &Vec<String>) -> Option<Self> {
        value
            .iter()
            .find_map(|tag| {
                let expected = "format:";
                if tag.len() < expected.len() {
                    // expected doesn't fit into tag
                    return None;
                }

                let start = &tag[0..expected.len()];
                if start != expected {
                    // expected not contained in tag
                    return None;
                }

                Some(&tag[expected.len()..])
            })
            .map(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::Arc;

    use hf_hub::Repo;

    use crate::datatypes::ClassLabel;

    #[test]
    fn format_from_array() {
        assert_eq!(
            Format::from_array(&vec!["format:parquet".to_string()]),
            Some(Format::Parquet)
        );
        assert_eq!(
            Format::from_array(&vec!["format:csv".to_string()]),
            Some(Format::Csv)
        );
        assert_eq!(
            Format::from_array(&vec!["format:json".to_string()]),
            Some(Format::Json)
        );
        assert_eq!(
            Format::from_array(&vec!["format:whatever".to_string()]),
            Some(Format::Other("whatever".to_string()))
        );
    }

    #[tokio::test]
    async fn verify_against_mnist() {
        let repo_info: RepoInfo = serde_json::from_str(
            &tokio::fs::read_to_string("./test_data/mnist.json")
                .await
                .unwrap(),
        )
        .unwrap();

        println!(
            "CardData::dataset_info: {:?}",
            repo_info.card_data.as_ref().unwrap().dataset_info
        );
        assert_eq!(
            repo_info.card_data.unwrap().dataset_info,
            Some(DatasetInfo::Object(DatasetInfoObj {
                config_name: Some("mnist".to_string()),
                download_size: Some(18157506.into()),
                dataset_size: Some(20098482.into()),
                splits: Some(vec![
                    DatasetSplit {
                        name: "train".to_owned(),
                        num_bytes: 17223300.into(),
                        num_examples: 60000.into()
                    },
                    DatasetSplit {
                        name: "test".to_owned(),
                        num_bytes: 2875182.into(),
                        num_examples: 10000.into()
                    }
                ]),
                features: Some(vec![
                    Feature::Typed {
                        dtype: Datatype::Primitive(PrimitiveDatatype::Image),
                        name: "image".to_owned(),
                    },
                    Feature::Typed {
                        dtype: Datatype::Label {
                            class_label: ClassLabel {
                                names: {
                                    let labels = vec![
                                        "0".to_string(),
                                        "1".to_string(),
                                        "2".to_string(),
                                        "3".to_string(),
                                        "4".to_string(),
                                        "5".to_string(),
                                        "6".to_string(),
                                        "7".to_string(),
                                        "8".to_string(),
                                        "9".to_string(),
                                    ];

                                    std::collections::HashMap::from_iter(
                                        labels
                                            .into_iter()
                                            .map(|label| (label.clone(), label.clone())),
                                    )
                                }
                            }
                        },
                        name: "label".to_owned(),
                    },
                ]),
            }))
        )
    }

    #[tokio::test]
    async fn verify_against_complex_dataset() {
        let repo_info: RepoInfo = serde_json::from_str(
            &tokio::fs::read_to_string("./test_data/nebius_SWE-rebench.json")
                .await
                .unwrap(),
        )
        .unwrap();
    }

    /// validate [`RepoInfo`] against most popular datasets on huggingface.co
    #[tokio::test]
    async fn validate_against_hub() {
        use futures::StreamExt;

        let limit = 100;
        let parallelism = 20;

        #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
        #[serde(untagged)]
        pub enum Gated {
            Bool(bool),
            String(String),
        }

        #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
        pub struct SearchDataset {
            id: String,
            author: String,
            disabled: bool,
            gated: Gated,
            #[serde(rename = "lastModified")]
            last_modified: String,
            likes: u64,
            #[serde(rename = "trendingScore", skip_serializing_if = "Option::is_none")]
            trending_score: Option<f64>,
            private: bool,
            sha: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            description: Option<String>,
            downloads: u64,
            tags: Vec<String>,
            #[serde(rename = "createdAt")]
            created_at: String,
            key: String,
        }

        let api = hf_hub::api::tokio::ApiBuilder::new().build().unwrap();
        let api = Arc::new(api);

        let endpoint = "https://huggingface.co";
        let url = format!("{endpoint}/api/datasets");
        //println!("Dataset search url: {url}");

        let res = api
            .client()
            .get(url)
            .query(&[
                ("limit", limit.to_string().as_str()),
                ("sort", "downloads"),
                ("direction", "-1"),
            ])
            .send()
            .await
            .unwrap();
        let data = res.bytes().await.unwrap();
        //println!("Received {} bytes", data.len());
        let search_datasets: Vec<SearchDataset> = match serde_json::from_slice(&data) {
            Ok(search_datasets) => search_datasets,
            Err(error) => {
                let data = String::from_utf8_lossy(&data);
                assert!(false, "{error:?}\nReturn data: {}", {
                    if data.len() > 500 {
                        format!("{}", &data[..500])
                    } else {
                        data.into_owned()
                    }
                });
                unreachable!();
            }
        };
        assert_eq!(search_datasets.len(), limit);

        let results: Vec<_> = futures::stream::iter(search_datasets)
            .map(|dataset| {
                let api = api.clone();
                async move {
                    let repo = Repo::new(dataset.id.to_owned(), hf_hub::RepoType::Dataset);

                    let res = api.repo(repo).info_request().send().await.unwrap();
                    let src = res.text().await.unwrap();
                    let repo_info: RepoInfo = match serde_json::from_str(&src) {
                        Ok(repo_info) => repo_info,
                        Err(error) => {
                            return Err(crate::single_line_error::SerdeError::new(
                                dataset.id, src, error,
                            ));
                        }
                    };

                    let format = Format::from_array(&repo_info.tags);
                    Ok((repo_info, format))
                }
            })
            .buffer_unordered(parallelism)
            .collect()
            .await;

        assert_eq!(results.len(), limit);
        let mut error_count: usize = 0;
        let width = textwrap::termwidth();
        for result in results {
            match result {
                Err(error) => {
                    error_count += 1;
                    eprintln!("{:width$}", error.prioritise_before(8));
                }
                Ok((dataset, format)) => {
                    /* println!("{:?}", dataset.id);
                    if format.is_none() {
                        println!(
                            "{} : {:?}",
                            dataset.id,
                            dataset.tags.iter().take(10).collect::<Vec<_>>()
                        );
                    } */
                }
            };
        }
        assert!(error_count == 0, "{error_count} errors found");
    }
}
