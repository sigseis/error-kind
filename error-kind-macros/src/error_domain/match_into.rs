// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use super::get_single_field;
use crate::common::{GenericsExt, crate_path};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Arm, DataEnum, DeriveInput, Expr, Result, Type, Variant, parse_quote};

// =============================================================================
// COMMON ITEMS
// =============================================================================

// -----------------------------------------------------------------------------
fn expand_match_into_impl_arm(_item: &DeriveInput, variant: &Variant) -> Result<Arm> {
    let variant_name = &variant.ident;
    Ok(parse_quote!(
        Self::#variant_name(kind) => ::core::convert::From::from(kind)
    ))
}

// -----------------------------------------------------------------------------
fn expand_match_into_impl_arms(item: &DeriveInput, data: &DataEnum) -> Result<Vec<Arm>> {
    data.variants
        .iter()
        .map(|variant| expand_match_into_impl_arm(item, variant))
        .collect()
}

// -----------------------------------------------------------------------------
fn expand_match_into_impl(item: &DeriveInput, data: &DataEnum) -> Result<Expr> {
    let arms = expand_match_into_impl_arms(item, data)?;
    Ok(parse_quote!(
        match self {
            #( #arms ),*
        }
    ))
}

// -----------------------------------------------------------------------------
fn expand_match_into_from_type(_item: &DeriveInput, variant: &Variant) -> Result<Type> {
    let field = get_single_field(variant)?;
    Ok(field.ty.clone())
}

// -----------------------------------------------------------------------------
fn expand_match_into_from_types(item: &DeriveInput, data: &DataEnum) -> Result<Vec<Type>> {
    data.variants
        .iter()
        .map(|variant| expand_match_into_from_type(item, variant))
        .collect()
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
pub(super) fn expand_trait_impl(input: &DeriveInput, data: &DataEnum) -> Result<TokenStream> {
    let crate_path = crate_path();
    let from_types = expand_match_into_from_types(input, data)?;
    let match_into_impl = expand_match_into_impl(input, data)?;
    let ident = &input.ident;
    let generics = input.generics.with_generic_params(&[
        parse_quote!(__ErrorDomainFromType: #(::core::convert::From<#from_types>)+*),
    ]);
    let (impl_generics, _type_generics, _where_clause) = generics.split_for_impl();
    let (_impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote!(
        impl #impl_generics #crate_path::details::MatchInto<__ErrorDomainFromType> for #ident #type_generics #where_clause {
            #[inline]
            fn match_into(self) -> __ErrorDomainFromType {
                #match_into_impl
            }
        }
    ))
}
