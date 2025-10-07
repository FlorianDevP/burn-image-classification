use std::{collections::HashMap, fmt};

use serde::{
    Deserialize, Serialize,
    de::{self, Deserializer, MapAccess, Visitor},
};
use serde_json::Number;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClassLabel {
    pub names: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Audio {
    pub sampling_rate: Number,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
//#[serde(from = "String", into = "String")]
#[serde(rename_all = "lowercase")]
pub enum PrimitiveDatatype {
    Image,
    Audio,
    String,
    Bool,
    Int64,
    Int32,
    Float64,
    Float32,
    #[serde(rename = "timestamp[s]")]
    Timestamp,
    //Unknown(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Datatype {
    Primitive(PrimitiveDatatype),
    Label { class_label: ClassLabel },
    Audio { audio: Audio },
}

/* impl From<&str> for PrimitiveDatatype {
    fn from(value: &str) -> Self {
        match value {
            "string" => Self::String,
            "image" => Self::Image,
            "bool" => Self::Bool,
            "int64" => Self::Int64,
            _ => Self::Unknown(value.to_owned()),
        }
    }
}

impl From<String> for PrimitiveDatatype {
    fn from(value: String) -> Self {
        match value.as_str() {
            "string" => Self::String,
            "image" => Self::Image,
            "bool" => Self::Bool,
            "int64" => Self::Int64,
            "int32" => Self::Int32,
            _ => Self::Unknown(value),
        }
    }
}

impl Into<String> for PrimitiveDatatype {
    fn into(self) -> String {
        match self {
            Self::String => "string".to_owned(),
            Self::Image => "image".to_owned(),
            Self::Bool => "bool".to_owned(),
            Self::Int64 => "int64".to_owned(),
            Self::Int32 => "int32".to_owned(),
            Self::Unknown(value) => value,
        }
    }
} */

/* impl<'de> Deserialize<'de> for ClassLabel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "snake_case")]
        enum Field {
            ClassLabel,
        }

        struct DatatypeVisitor;

        impl<'de> Visitor<'de> for DatatypeVisitor {
            type Value = Datatype;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("enum Datatype")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(Datatype::Primitive(v.into()))
            }

            /* fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
            where
                V: serde::de::SeqAccess<'de>,
            {
                let class_label: ClassLabel = seq
                    .next_element()?
                    .ok_or_else(|| de::Error::invalid_length(0, &self))?;
                Ok(Datatype::Label { class_label })
            } */

            fn visit_map<V>(self, mut map: V) -> Result<Self::Value, V::Error>
            where
                V: MapAccess<'de>,
            {
                let mut class_label = None;
                while let Some(key) = map.next_key()? {
                    match key {
                        Field::ClassLabel => {
                            if class_label.is_some() {
                                return Err(de::Error::duplicate_field("class_label"));
                            }
                            class_label = Some(map.next_value()?);
                        }
                    }
                }
                let class_label =
                    class_label.ok_or_else(|| de::Error::missing_field("class_label"))?;
                Ok(Datatype::Label { class_label })
            }
        }

        //const FIELDS: &[&str] = &["class_label"];
        deserializer.deserialize_any(DatatypeVisitor)
        //deserializer.deserialize_struct("Datatype", FIELDS, DatatypeVisitor)
    }
} */

/* impl<'de> Deserialize<'de> for PrimitiveDatatype {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct PrimitiveDatatypeVisitor;

        impl<'de> Visitor<'de> for PrimitiveDatatypeVisitor {
            type Value = PrimitiveDatatype;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("string like any variant of enum PrimitiveDatatype")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(v.into())
            }

            fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(v.into())
            }
        }

        deserializer.deserialize_str(PrimitiveDatatypeVisitor)
    }
}

impl<'de> Deserialize<'de> for Datatype {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "snake_case")]
        enum Field {
            ClassLabel,
        }

        struct DatatypeVisitor;

        impl<'de> Visitor<'de> for DatatypeVisitor {
            type Value = Datatype;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("enum Datatype")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(Datatype::Primitive(v.into()))
            }

            /* fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
            where
                V: serde::de::SeqAccess<'de>,
            {
                let class_label: ClassLabel = seq
                    .next_element()?
                    .ok_or_else(|| de::Error::invalid_length(0, &self))?;
                Ok(Datatype::Label { class_label })
            } */

            fn visit_map<V>(self, mut map: V) -> Result<Self::Value, V::Error>
            where
                V: MapAccess<'de>,
            {
                let mut class_label = None;
                while let Some(key) = map.next_key()? {
                    match key {
                        Field::ClassLabel => {
                            if class_label.is_some() {
                                return Err(de::Error::duplicate_field("class_label"));
                            }
                            class_label = Some(map.next_value()?);
                        }
                    }
                }
                let class_label =
                    class_label.ok_or_else(|| de::Error::missing_field("class_label"))?;
                Ok(Datatype::Label { class_label })
            }
        }

        //const FIELDS: &[&str] = &["class_label"];
        deserializer.deserialize_any(DatatypeVisitor)
        //deserializer.deserialize_struct("Datatype", FIELDS, DatatypeVisitor)
    }
} */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_datatype_primitive() {
        #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
        struct TestType {
            datatype: Datatype,
        }

        fn parse(json: &str) -> TestType {
            let result = serde_json::from_str(json);
            assert!(result.is_ok(), "{:?}", json);
            let datatype: TestType = result.unwrap();
            println!("{:?}", datatype);
            datatype
        }

        assert_eq!(
            parse(r#"{ "datatype": "string" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::String)
            }
        );
        assert_eq!(
            parse(r#"{ "datatype": "image" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::Image)
            }
        );

        assert_eq!(
            parse(r#"{ "datatype": "int32" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::Int32)
            }
        );
        assert_eq!(
            parse(r#"{ "datatype": "int64" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::Int64)
            }
        );

        assert_eq!(
            parse(r#"{ "datatype": "float32" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::Float32)
            }
        );
        assert_eq!(
            parse(r#"{ "datatype": "float64" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::Float64)
            }
        );

        assert_eq!(
            parse(r#"{ "datatype": "bool" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::Bool)
            }
        );

        assert_eq!(
            parse(r#"{ "datatype": "timestamp[s]" }"#),
            TestType {
                datatype: Datatype::Primitive(PrimitiveDatatype::Timestamp)
            }
        );
    }

    #[test]
    fn test_datatype_label() {
        let json = r#"
            {
                "class_label": {
                    "names": ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]
                }
            }
        "#;
        let datatype: Datatype = serde_json::from_str(json).unwrap();
        println!("{:?}", datatype);
        assert_eq!(
            datatype,
            Datatype::Label {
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

                        HashMap::from_iter(
                            labels
                                .into_iter()
                                .map(|label| (label.clone(), label.clone())),
                        )
                    }
                }
            }
        );
    }
}
