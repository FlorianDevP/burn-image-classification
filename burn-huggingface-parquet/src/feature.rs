use std::fmt;

use serde::{
    Deserialize, Serialize,
    de::{self, Deserializer, MapAccess, Visitor},
};

use crate::datatypes::{Datatype, PrimitiveDatatype};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Feature {
    Typed {
        name: String,
        dtype: Datatype,
    },
    List {
        name: String,
        #[serde(alias = "list")]
        sequence: PrimitiveDatatype,
    },
    Sequence {
        name: String,
        #[serde(alias = "list")]
        sequence: Vec<Feature>,
    },
    Struct {
        name: String,
        #[serde(rename = "struct")]
        object: Vec<Feature>,
    },
}

/* struct FeatureVisitor;

impl<'de> Deserialize<'de> for Feature {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(FeatureVisitor)
        /* const FIELDS: &[&str] = &["name"];
        deserializer.deserialize_struct("Feature", FIELDS, FeatureVisitor) */
    }
}

impl<'de> Visitor<'de> for FeatureVisitor {
    type Value = Feature;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("struct like any variant of enum Feature")
    }

    fn visit_map<V>(self, mut map: V) -> Result<Self::Value, V::Error>
    where
        V: MapAccess<'de>,
    {
        #[derive(Debug, Deserialize)]
        #[serde(field_identifier, rename_all = "snake_case")]
        enum Field {
            Name,
            Dtype,
            List,
        }

        #[derive(Debug, Deserialize)]
        #[serde(untagged)]
        enum ListValue {
            Primitive(PrimitiveDatatype),
            List(Vec<Feature>),
        }

        let mut name = None;
        let mut dtype = None;
        let mut list: Option<ListValue> = None;
        loop {
            let key = match map.next_key() {
                Ok(Some(key)) => key,
                // consume/ignore unrecognized keys
                Err(_) => continue,
                Ok(None) => break,
            };
            //println!("{key:?}");
            match key {
                Field::Name => {
                    if name.is_some() {
                        return Err(de::Error::duplicate_field("name"));
                    }
                    name = Some(map.next_value()?);
                }
                Field::Dtype => {
                    if dtype.is_some() {
                        return Err(de::Error::duplicate_field("dtype"));
                    }
                    dtype = Some(map.next_value()?);
                }
                Field::List => {
                    if list.is_some() {
                        return Err(de::Error::duplicate_field("list"));
                    }
                    list = Some(match map.next_value() {
                        Ok(value) => value,
                        Err(error) => {
                            //println!("{}", error);
                            continue;
                        }
                    });
                }
            }
        }

        let name = name.ok_or_else(|| de::Error::missing_field("name"))?;
        //println!("{dtype:?} {list:?}");
        match (dtype, list) {
            (Some(dtype), None) => Ok(Feature::Typed { dtype, name }),
            (None, Some(ListValue::Primitive(list))) => Ok(Feature::Sequence {
                sequence: list,
                name,
            }),
            (None, Some(ListValue::List(list))) => Ok(Feature::List { list, name }),
            _ => Err(de::Error::custom("invalid combination of fields")),
        }
    }
} */

#[cfg(test)]
mod tests {
    use super::*;

    use crate::datatypes::ClassLabel;

    #[test]
    fn features() {
        fn parse<'de, T: Deserialize<'de> + fmt::Debug>(json: &'de str) -> T {
            let result = serde_json::from_str(json);
            assert!(
                result.is_ok(),
                "{:?}\nInput: {:?}",
                result.unwrap_err(),
                json
            );
            let data: T = result.unwrap();
            println!("{:?}", data);
            data
        }

        // Feature::Typed(PrimitiveDatatype)
        assert_eq!(
            parse::<Feature>(r#"{ "name": "some_string", "dtype": "string" }"#),
            Feature::Typed {
                name: "some_string".to_owned(),
                dtype: Datatype::Primitive(PrimitiveDatatype::String),
            }
        );
        assert_eq!(
            parse::<Feature>(r#"{ "name": "some_image", "dtype": "image" }"#),
            Feature::Typed {
                name: "some_image".to_owned(),
                dtype: Datatype::Primitive(PrimitiveDatatype::Image),
            }
        );
        assert_eq!(
            parse::<Feature>(r#"{ "name": "some_bool", "dtype": "bool" }"#),
            Feature::Typed {
                name: "some_bool".to_owned(),
                dtype: Datatype::Primitive(PrimitiveDatatype::Bool),
            }
        );
        assert_eq!(
            parse::<Feature>(r#"{ "name": "some_int64", "dtype": "int64" }"#),
            Feature::Typed {
                name: "some_int64".to_owned(),
                dtype: Datatype::Primitive(PrimitiveDatatype::Int64),
            }
        );

        // Feature::Typed(ClassLabel)
        assert_eq!(
            parse::<Feature>(
                r#"{ "name": "label", "dtype": { "class_label": { "names": { "0": "0", "1": "1" } } } }"#
            ),
            Feature::Typed {
                name: "label".to_owned(),
                dtype: Datatype::Label {
                    class_label: ClassLabel {
                        names: std::collections::HashMap::from_iter(vec![
                            ("0".to_string(), "0".to_string()),
                            ("1".to_string(), "1".to_string())
                        ])
                    }
                },
            }
        );

        // Feature::Sequence(PrimitiveDatatype)
        assert_eq!(
            parse::<Feature>(r#"{ "name": "images", "list": "image" }"#),
            Feature::List {
                name: "images".to_owned(),
                sequence: PrimitiveDatatype::String,
            }
        );

        assert_eq!(
            parse::<Feature>(r#"{ "name": "images", "sequence": "image" }"#),
            Feature::List {
                name: "images".to_owned(),
                sequence: PrimitiveDatatype::String,
            }
        );

        // Feature::List(Vec<Feature>)
        assert_eq!(
            parse::<Feature>(
                r#"{ "name": "images", "list": [
                    {
                        "name": "assistant",
                        "dtype": "string"
                    },
                    {
                        "name": "system",
                        "dtype": "string"
                    },
                    {
                        "name": "user",
                        "dtype": "string"
                    }
                ] }"#
            ),
            Feature::Sequence {
                name: "images".to_owned(),
                sequence: vec![
                    Feature::Typed {
                        name: "assistant".to_owned(),
                        dtype: Datatype::Primitive(PrimitiveDatatype::String)
                    },
                    Feature::Typed {
                        name: "system".to_owned(),
                        dtype: Datatype::Primitive(PrimitiveDatatype::String)
                    },
                    Feature::Typed {
                        name: "user".to_owned(),
                        dtype: Datatype::Primitive(PrimitiveDatatype::String)
                    }
                ],
            }
        );

        // Feature::Struct(Vec<Feature>)
        assert_eq!(
            parse::<Feature>(
                r#"{ "name": "meta", "struct": [
                    {
                        "name": "commit_name",
                        "dtype": "string"
                    },
                    {
                        "name": "has_test_patch",
                        "dtype": "bool"
                    },
                    {
                        "name": "num_modified_files",
                        "dtype": "int64"
                    }
                ] }"#
            ),
            Feature::Struct {
                name: "meta".to_owned(),
                object: vec![
                    Feature::Typed {
                        name: "commit_name".to_owned(),
                        dtype: Datatype::Primitive(PrimitiveDatatype::String)
                    },
                    Feature::Typed {
                        name: "has_test_patch".to_owned(),
                        dtype: Datatype::Primitive(PrimitiveDatatype::Bool)
                    },
                    Feature::Typed {
                        name: "num_modified_files".to_owned(),
                        dtype: Datatype::Primitive(PrimitiveDatatype::Int64)
                    }
                ],
            }
        );
    }
}
