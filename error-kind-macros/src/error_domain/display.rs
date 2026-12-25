// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::common::{ErrorFmt, GenericsExt};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Arm, DataEnum, DeriveInput, Expr, Result, Variant, parse_quote};

// =============================================================================
// COMMON ITEMS
// =============================================================================

// -----------------------------------------------------------------------------
fn expand_fmt_match_arm(_item: &DeriveInput, variant: &Variant) -> Result<Arm> {
    let variant_name = &variant.ident;
    let expr = ErrorFmt::error_domain_expr(&variant.ident, variant.attrs.iter())?;
    Ok(parse_quote!(
        Self::#variant_name(field_0) => {
            #expr
        }
    ))
}

// -----------------------------------------------------------------------------
fn expand_fmt_match_arms(item: &DeriveInput, data: &DataEnum) -> Result<Vec<Arm>> {
    data.variants
        .iter()
        .map(|variant| expand_fmt_match_arm(item, variant))
        .collect()
}

// -----------------------------------------------------------------------------
fn expand_fmt_impl(item: &DeriveInput, data: &DataEnum) -> Result<Expr> {
    let arms = expand_fmt_match_arms(item, data)?;
    Ok(parse_quote!(
        match self {
            #( #arms ),*
        }
    ))
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
pub(super) fn expand_trait_impl(input: &DeriveInput, data: &DataEnum) -> Result<TokenStream> {
    let fmt_impl = expand_fmt_impl(input, data)?;
    let ident = &input.ident;
    let generics = input
        .generics
        .with_type_bounds(&[parse_quote!(::core::fmt::Display)]);
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    Ok(quote!(
        impl #impl_generics ::core::fmt::Display for #ident #type_generics #where_clause {
            fn fmt(&self, __ErrorCode_Formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                #fmt_impl
            }
        }
    ))
}
