use eyre::{Context, OptionExt, ensure, eyre};
use itertools::Itertools;
use sophia::api::prelude::*;
use sophia::api::source::Source;
use sophia::api::{
    ns::rdf,
    term::{BnodeId, SimpleTerm},
};
use sophia::inmem::graph::LightGraph;
use sophia::inmem::index::{SimpleTermIndex, TermIndex, TermIndexFullError};

/// The schema.org namespace.
mod sc {
    use sophia::api::{
        namespace,
        term::{SimpleTerm, Term},
    };

    pub fn starts_with(term: SimpleTerm) -> bool {
        term.iri()
            .map(|iri| iri.as_str().starts_with(self::PREFIX.as_str()))
            .unwrap_or(false)
    }

    namespace! {
        "https://schema.org/",
        name,
        sameAs,
        // Dataset properties
        description,
        license,
        url,
        creator,
        datePublished,
        keywords,
        publisher,
        version,
        dateCreated,
        dateModified,
        sdLicence,
        inLanguage,
        distribution,
        // FileObject properties
        contentUrl,
        contentSize,
        sha25,
        // FileObject & FileSet properties
        encodingFormat,
        // datatypes
        Dataset,
        Boolean,
        Date,
        DateTime,
        Float,
        Integer,
        Number,
        Text,
        URL,
        Language,
        Person,
        Organization,
        DefinedTerm,
        CreativeWork,
        GeoCoordinates,
        GeoShape,
        ImageObject
    }
}

/// Croissant vocabulary
mod cr {
    use sophia::api::{
        namespace,
        term::{SimpleTerm, Term},
    };

    pub fn starts_with(term: SimpleTerm) -> bool {
        term.iri()
            .map(|iri| iri.as_str().starts_with(self::PREFIX.as_str()))
            .unwrap_or(false)
    }

    namespace! {
        "http://mlcommons.org/croissant/",
        RecordSet,
        FileObject,
        FileSet,
        Field,
        Split,
        DataSource,
        DataType,
        Reference,
        Extract,
        Transform,
        Format,
        JSON,
        CSV,
        // Datatypes
        Label,
        SegmentationMask,
        BoundingBox,
        // Shared properties
        source,
        containedIn,
        // Dataset properties
        distribution,
        isLiveDataset,
        citeAs,
        // RecordSet properties
        field,
        key,
        data,
        example,
        // FileSet properties
        includes,
        excludes,
        // Field properties
        dataType,
        repeated,
        equivalentProperty,
        references,
        subField,
        parentField,
        // DataSource properties
        fileObject,
        fileSet,
        recordSet,
        extract,
        transform,
        format,
        // Extract properties
        fileProperty,
        column,
        jsonPath,
        // Transform properties (optional)
        delimiter,
        regex,
        jsonQuery
    }
}

/// Dublin Core terms.
mod dct {
    use sophia::api::{
        namespace,
        term::{SimpleTerm, Term},
    };

    pub fn starts_with(term: SimpleTerm) -> bool {
        term.iri()
            .map(|iri| iri.as_str().starts_with(self::PREFIX.as_str()))
            .unwrap_or(false)
    }

    namespace! {
        "http://purl.org/dc/terms/",
        conformsTo
    }
}

/// Wikidata namespace
mod wd {
    use sophia::api::{
        namespace,
        term::{SimpleTerm, Term},
    };

    pub fn starts_with(term: SimpleTerm) -> bool {
        term.iri()
            .map(|iri| iri.as_str().starts_with(self::PREFIX.as_str()))
            .unwrap_or(false)
    }

    namespace! {
        "http://www.wikidata.org/wiki/",
        Q48277
    }
}

#[derive(Debug)]
pub enum MatchError<E> {
    NotOne,
    Failure(E),
}

impl<E> From<E> for MatchError<E> {
    fn from(error: E) -> Self {
        Self::Failure(error)
    }
}

impl<E> core::fmt::Display for MatchError<E>
where
    E: core::fmt::Display,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotOne => write!(f, "Not found one match"),
            Self::Failure(error) => write!(f, "{error}"),
        }
    }
}

impl<E> core::error::Error for MatchError<E> where E: core::error::Error + Send + Sync + 'static {}

pub trait MatchIter: Iterator {
    fn one<T, E>(mut self) -> Result<T, MatchError<E>>
    where
        Self: Sized + Iterator<Item = Result<T, E>>,
        E: core::error::Error + Send + Sync + 'static,
    {
        self.next().ok_or(MatchError::NotOne)?.map_err(Into::into)
    }

    fn atleast_one<E, T>(mut self) -> Result<bool, E>
    where
        Self: Sized + Iterator<Item = Result<T, E>>,
        E: core::error::Error + Send + Sync + 'static,
    {
        match self.next() {
            Some(Ok(_)) => Ok(true),
            Some(Err(error)) => Err(error),
            None => Ok(false),
        }
    }

    fn one_required<E, T>(mut self) -> Result<(), MatchError<E>>
    where
        Self: Sized + Iterator<Item = Result<T, E>>,
        E: core::error::Error + Send + Sync + 'static,
    {
        match self.next() {
            Some(Ok(_)) => Ok(()),
            Some(Err(error)) => Err(error.into()),
            None => Err(MatchError::NotOne),
        }
    }

    fn try_find<T, E, P>(mut self, mut predicate: P) -> Result<T, MatchError<E>>
    where
        Self: Sized + Iterator<Item = Result<T, E>>,
        E: core::error::Error + Send + Sync + 'static,
        P: FnMut(&T) -> bool,
    {
        while let Some(value) = self.next() {
            let value = value?;

            if predicate(&value) {
                return Ok(value);
            }
        }
        Err(MatchError::NotOne)
    }
}

impl<T> MatchIter for T where T: Iterator + ?Sized {}

struct TermMatcher {
    index: SimpleTermIndex<u32>,
}

impl TermMatcher {
    fn new<T: Term>(iter: impl IntoIterator<Item = T>) -> Result<Self, TermIndexFullError> {
        let mut index = SimpleTermIndex::<u32>::new();
        for item in iter.into_iter() {
            index.ensure_index(item)?;
        }
        Ok(Self { index })
    }

    fn extend<T: Term>(
        &mut self,
        iter: impl IntoIterator<Item = T>,
    ) -> Result<(), TermIndexFullError> {
        for item in iter.into_iter() {
            self.index.ensure_index(item)?;
        }
        Ok(())
    }
}

// TODO: namespace macro combines matcher and sophia::namespace

#[macro_export]
macro_rules! matcher {
    ($($suffix:path),*) => {
        pub fn matcher<I: TermIndex>(mut index: I) -> Result<I, I::Error> {
            $(
                index.ensure_index($suffix)?;
            )*
            Ok(index)
        }
    };
}
trace_macros!(true);
matcher!(
    sc::url,
    sc::name,
    cr::key,
    cr::data,
    cr::example,
    cr::source
);

macro_rules! indexes {
    {$index:ident; $($module:ident $(:: $suffix:tt)+),*} => {
        $(
            indexes!( $index; $module :: ; $($suffix),* );
        )*
    };

    // separate the module path from the suffix
    ($index:ident; $($module:ident ::)+ ; $head:ident , $($tail:ident),+) => {
        indexes!( $index; $($module ::)* $head :: ; $($tail),* );
    };

    ($index:ident; $($module:ident ::)+ ; $suffix:ident) => {
        let $suffix = $index.ensure_index($($module ::)+ $suffix)?;
    };
}
trace_macros!(false);

pub fn parse_croissant(data: &str) -> eyre::Result<()> {
    // parse JSON-LD into quad source, then collect into in-memory graph
    let quad_source = sophia::jsonld::parse_str(data);
    let graph: LightGraph = quad_source.to_triples().collect_triples()?;

    let root_node = BnodeId::new_unchecked_const("0");
    graph
        .triples_matching([root_node], Any, Any)
        .one_required()
        .context("Document does not have a root node")?;
    ensure!(
        graph.contains(root_node, rdf::type_, sc::Dataset)?,
        "Document not a valid Croissant Dataset"
    );

    let triple = graph
        .triples_matching([root_node], [sc::url], Any)
        .one()
        .context("Document does not have a url")?;
    let url = triple
        .to_o()
        .lexical_form()
        .ok_or_eyre("Dataset url is not a string")?;
    println!("url: {url:?}");

    let mut index = SimpleTermIndex::<u32>::new();
    trace_macros!(true);
    indexes! {
        index;
        sc::url,
        sc::description,
        cr::key,
        cr::data,
        cr::example,
        cr::source
    };
    trace_macros!(false);

    let name = None;
    let description = None;
    let alternate_name = None;
    let url = None;
    let conforms_to = None;
    let keywords = None;
    let creator = None;
    let distribution = None;
    let record_set = None;

    let triples = graph.triples_matching([root_node], Any, Any);
    for result in triples {
        let triple = result?;

        let iri = match triple.p() {
            SimpleTerm::Iri(iri_ref) => iri_ref,
            _ => continue,
        };

        let mut index = TermMatcher::new([sc::name]);

        println!("{triple:?}");
    }

    /* println!("schema.org:");
    // Iter over all instances of schema.org types
    graph
        .triples_matching(Any, sc::starts_with, Any)
        .for_each_item(|t| {
            println!("{:?}", t.p());
        })?;
    println!("schema.org objects:");
    graph
        .triples_matching(Any, Any, sc::starts_with)
        .for_each_item(|t| {
            println!("{:?}", t.o());
        })?;

    println!("Croissant:");
    graph
        .triples_matching(Any, cr::starts_with, Any)
        .for_each_item(|t| {
            println!("{:?}", t.p());
        })?;
    println!("Croissant objects:");
    graph
        .triples_matching(Any, Any, cr::starts_with)
        .for_each_item(|t| {
            println!("{:?}", t.o());
        })?; */

    /* for result in graph.triples_matching([root_node], [sc::keywords], Any) {
        let triple = result?;

        let object = triple.o();
        if let Some(literal) = object.lexical_form() {
            println!("{:?}", literal);
        }
    } */

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn croissant_reduced() {
        let data = std::fs::read_to_string("./test_data/croissant_reduced.json").unwrap();
        parse_croissant(&data).unwrap();

        //let croissant = parse_croissant(&data).unwrap();
        /* println!(
            "CardData::dataset_info: {:?}",
            repo_info.card_data.as_ref().unwrap().dataset_info
        ); */
    }

    #[test]
    fn croissant_full() {
        let data = std::fs::read_to_string("./test_data/croissant_full.json").unwrap();
        parse_croissant(&data).unwrap();

        //let croissant = parse_croissant(&data).unwrap();
        /* println!(
            "CardData::dataset_info: {:?}",
            repo_info.card_data.as_ref().unwrap().dataset_info
        ); */
    }
}
