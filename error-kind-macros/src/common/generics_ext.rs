// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use syn::punctuated::Punctuated;
use syn::token::Where;
use syn::{GenericParam, Generics, TypeParamBound, WhereClause, WherePredicate};

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
pub trait GenericsExt {
    fn with_generic_params(&self, params: &[GenericParam]) -> Self;
    fn with_type_bounds(&self, bounds: &[TypeParamBound]) -> Self;
    fn with_where_predicates(&self, clauses: &[WherePredicate]) -> Self;
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl GenericsExt for Generics {
    fn with_generic_params(&self, params: &[GenericParam]) -> Self {
        let mut generics = self.clone();
        generics.params.extend(params.iter().cloned());
        generics
    }
    fn with_type_bounds(&self, bounds: &[TypeParamBound]) -> Self {
        let mut generics = self.clone();
        for ty_param in generics.type_params_mut() {
            ty_param.bounds.extend(bounds.iter().cloned());
        }
        generics
    }
    fn with_where_predicates(&self, clauses: &[WherePredicate]) -> Self {
        let mut generics = self.clone();
        let where_clause = generics.where_clause.get_or_insert_with(|| WhereClause {
            where_token: Where::default(),
            predicates: Punctuated::new(),
        });
        where_clause.predicates.extend(clauses.iter().cloned());
        generics
    }
}
