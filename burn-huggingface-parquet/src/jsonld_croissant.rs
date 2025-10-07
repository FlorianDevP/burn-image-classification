use std::sync::Arc;

use hf_hub::Repo;

use contextual::WithContext;
use json_ld::{
    JsonLdProcessor, Options, RemoteDocument,
    rdf_types::{
        dataset,
        vocabulary::{IndexVocabulary, IriVocabulary, IriVocabularyMut, LiteralVocabulary},
    },
    syntax::{Parse, Value},
};
use static_iref::iri;

/// croissant only works for datasets stored as parquet files
/// example csv dataset: https://huggingface.co/api/datasets/google/simpleqa-verified/croissant
pub async fn download() {
    let api = hf_hub::api::tokio::ApiBuilder::new().build().unwrap();
    let api = Arc::new(api);

    let repo = Repo::new("ylecun/mnist".to_owned(), hf_hub::RepoType::Dataset);

    let endpoint = "https://huggingface.co";
    let url = format!("{endpoint}/api/{}/croissant", repo.url());
    println!("{url}");
    let res = api.client().get(&url).send().await.unwrap();
    let dataset_croissant = res.text().await.unwrap();

    {
        let mut vocabulary: IndexVocabulary = IndexVocabulary::new();
        let dataset_endpoint_iri = vocabulary.insert_owned(iref::IriBuf::new(url).unwrap());

        let input = RemoteDocument::new(
            // We use `IriIndex` as IRI type.
            Some(dataset_endpoint_iri),
            // Optional content type.
            Some("application/ld+json".parse().unwrap()),
            // Parse the file.
            Value::parse_str(&dataset_croissant)
                .expect("unable to parse dataset croissant")
                .0,
        );

        // Use `NoLoader` as we won't need to load any remote document.
        let mut loader = json_ld::NoLoader;

        // Expand the "remote" document.
        let expanded = input
            .expand_with(&mut vocabulary, &mut loader)
            .await
            .expect("expansion failed");

        /* let main_node = expanded.main_node().unwrap();
        println!("{:?}", main_node.); */
        /* for object in expanded {
            if let Some(id) = object.id() {
                let name = object
                    .as_node()
                    .unwrap()
                    .get_any(&iri!("http://xmlns.com/foaf/0.1/name"))
                    .unwrap()
                    .as_str()
                    .unwrap();

                println!("id: {id}");
                println!("name: {name}");
            }
        } */

        /* let literal =
            json_ld::rdf_types::Literal::new("smolagents/aguvis-stage-2".to_owned(), None);
        vocabulary.get_literal(literal.as_ref()).unwrap(); */

        //println!("{}", value.with(&vocabulary))
    }

    /* {
        let input = RemoteDocument::new(
            // We use `IriBuf` as IRI type.
            Some(iri!("https://example.com/sample.jsonld").to_owned()),
            // Optional content type.
            Some("application/ld+json".parse().unwrap()),
            // Parse the file.
            Value::parse_str(
                r#"
        {
            "@context": {
                "name": "http://xmlns.com/foaf/0.1/name"
            },
            "@id": "https://www.rust-lang.org",
            "name": "Rust Programming Language"
        }"#,
            )
            .expect("unable to parse file")
            .0,
        );

        // Use `NoLoader` as we won't need to load any remote document.
        let mut loader = json_ld::NoLoader;

        // Expand the "remote" document.
        let expanded = input.expand(&mut loader).await.expect("expansion failed");

        for object in expanded {
            if let Some(id) = object.id() {
                let name = object
                    .as_node()
                    .unwrap()
                    .get_any(&iri!("http://xmlns.com/foaf/0.1/name"))
                    .unwrap()
                    .as_str()
                    .unwrap();

                println!("id: {id}");
                println!("name: {name}");
            }
        }
    } */
}
