// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use crate::common::{ErrorFmt, GenericsExt};
use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{
    Arm, Attribute, DataEnum, DeriveInput, Error, Expr, Field, Fields, Ident, Lit, Result, Variant,
    parse_quote,
};

// =============================================================================
// COMMON ITEMS
// =============================================================================

// -----------------------------------------------------------------------------
fn extract_attributed_field_name(attr: &Attribute) -> Result<String> {
    const ERROR: &str =
        "#[derive(ErrorKind)]: expected a string literal for the attributed field name";
    let nv = attr.meta.require_name_value()?;
    match &nv.value {
        Expr::Lit(expr) => match &expr.lit {
            Lit::Str(name) => Ok(name.value()),
            _ => Err(Error::new_spanned(&nv.value, ERROR)),
        },
        _ => Err(Error::new_spanned(&nv.value, ERROR)),
    }
}

// -----------------------------------------------------------------------------
fn format_field_expression(field: &Field, idx: usize) -> Result<Expr> {
    let name_attributes = field
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("name"))
        .collect::<Vec<_>>();
    let name_attribute = match &name_attributes[..] {
        [] => None,
        [attr] => Some(*attr),
        [_, attr, ..] => {
            return Err(Error::new(
                attr.span(),
                "#[derive(ErrorKind)]: more than one #[name] attribute found on the same field",
            ));
        }
    };
    let name_attribute = name_attribute
        .map(extract_attributed_field_name)
        .transpose()?;

    let (display_name, field_name) = match &field.ident {
        None => (format!("{idx}"), format!("field_{idx}")),
        Some(ident) => (ErrorFmt::get_ident_label(ident), ident.to_string()),
    };
    let display_name = name_attribute.unwrap_or(display_name);
    let format = format!("\n  {display_name}: {{{field_name}}}");
    Ok(parse_quote!(write!(__ErrorCode_Formatter, #format)))
}

// -----------------------------------------------------------------------------
fn expand_fmt_match_arm(_item: &DeriveInput, variant: &Variant) -> Result<Arm> {
    let variant_name = &variant.ident;
    Ok(match &variant.fields {
        Fields::Named(fields) => {
            let field_names: Vec<_> = fields
                .named
                .iter()
                .filter_map(|f| f.ident.as_ref())
                .collect();
            let expr = ErrorFmt::error_kind_expr(
                &variant.ident,
                variant.attrs.iter(),
                fields
                    .named
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format_field_expression(f, i))
                    .collect::<Result<_>>()?,
            )?;
            parse_quote!(Self::#variant_name { #(#field_names),* } => #expr)
        }
        Fields::Unit => {
            let expr = ErrorFmt::error_kind_expr(&variant.ident, variant.attrs.iter(), Vec::new())?;
            parse_quote!(Self::#variant_name => #expr)
        }
        Fields::Unnamed(fields) => {
            let field_names: Vec<_> = fields
                .unnamed
                .iter()
                .enumerate()
                .map(|(i, f)| Ident::new(&format!("field_{i}"), f.span()))
                .collect();
            let expr = ErrorFmt::error_kind_expr(
                &variant.ident,
                variant.attrs.iter(),
                fields
                    .unnamed
                    .iter()
                    .enumerate()
                    .map(|(i, f)| format_field_expression(f, i))
                    .collect::<Result<_>>()?,
            )?;
            parse_quote!(
                Self::#variant_name(#(#field_names),*) => {
                    #expr
                }
            )
        }
    })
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
pub fn expand_display_impl(input: &DeriveInput, data: &DataEnum) -> Result<TokenStream> {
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
