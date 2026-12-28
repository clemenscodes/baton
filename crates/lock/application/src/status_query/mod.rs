use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use std::marker::PhantomData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct StatusQuery<QueryErrorType> {
    query_error: PhantomData<QueryErrorType>,
}

impl<QueryErrorType> Layer for StatusQuery<QueryErrorType> {
    type Layer = ApplicationLayer;
}

impl<QueryErrorType> Query for StatusQuery<QueryErrorType> {
    type Output = Result<Vec<String>, QueryErrorType>;
}

impl<QueryErrorType> From<()> for StatusQuery<QueryErrorType> {
    fn from(_: ()) -> Self {
        let query_error = PhantomData;
        Self { query_error }
    }
}
