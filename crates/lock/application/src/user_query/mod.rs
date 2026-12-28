use crate::RequestError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use lock_core_name::LockName;
use std::marker::PhantomData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UserQuery<QueryErrorType> {
    lock_name: LockName,
    query_error: PhantomData<QueryErrorType>,
}

impl<QueryErrorType> Layer for UserQuery<QueryErrorType> {
    type Layer = ApplicationLayer;
}

impl<QueryErrorType> Query for UserQuery<QueryErrorType> {
    type Output = Result<Vec<String>, QueryErrorType>;
}

impl<QueryErrorType> UserQuery<QueryErrorType> {
    pub fn lock_text(&self) -> &str {
        self.lock_name.text()
    }

    pub(crate) fn lock_name(&self) -> &LockName {
        &self.lock_name
    }
}

impl<QueryErrorType> TryFrom<String> for UserQuery<QueryErrorType> {
    type Error = RequestError;

    fn try_from(lock_text: String) -> Result<Self, Self::Error> {
        let lock_name = LockName::try_from(lock_text)?;
        let query_error = PhantomData;
        Ok(Self {
            lock_name,
            query_error,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_user_query_contains_its_lock() {
        let user_query = UserQuery::<()>::try_from(String::from("rtx3080")).unwrap();

        assert_eq!(user_query.lock_text(), "rtx3080");
        assert!(UserQuery::<()>::try_from(String::new()).is_err());
    }
}
