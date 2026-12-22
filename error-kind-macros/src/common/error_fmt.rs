// =============================================================================
// USES
// =============================================================================

// -----------------------------------------------------------------------------
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Error, Expr, Ident, LitStr, Result, Token};
use typed_ident::ToTypedIdent;

// =============================================================================
// TYPES
// =============================================================================

// -----------------------------------------------------------------------------
// Used when something is parsed like a format operation (#[error("...", ...)]).
// -----------------------------------------------------------------------------
pub struct ErrorFmt {
    pub format: LitStr,
    pub values: syn::punctuated::Punctuated<Expr, Token![,]>,
}

// =============================================================================
// IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl ErrorFmt {
    pub fn get_ident_label(ident: &Ident) -> String {
        ident
            .to_typed_ident()
            .words()
            .type_erased()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }
    fn get_error_attr<'a>(
        macro_name: &str,
        attrs: impl Iterator<Item = &'a Attribute>,
    ) -> Result<Option<Self>> {
        let error_attributes = attrs
            .filter(|attr| attr.path().is_ident("error"))
            .map(|attr| (attr.span(), attr.parse_args::<Self>()))
            .collect::<Vec<_>>();
        if let Some((span, _)) = error_attributes.get(1) {
            return Err(Error::new(
                *span,
                format!(
                    "#[derive({macro_name})]: more than one #[error] attribute found on the same variant"
                ),
            ));
        }
        error_attributes
            .into_iter()
            .next()
            .map(|(_, a)| a)
            .transpose()
    }
    pub fn error_domain_expr<'a>(
        ident: &Ident,
        attrs: impl Iterator<Item = &'a Attribute>,
    ) -> Result<TokenStream> {
        let Some(args) = Self::get_error_attr("ErrorDomain", attrs)? else {
            let display_name = Self::get_ident_label(ident);
            let format = format!("{display_name}: {{field_0}}");
            return Ok(quote!(write!(__ErrorCode_Formatter, #format)));
        };

        let format = &args.format;
        let values = &args.values;
        Ok(quote!(write!(__ErrorCode_Formatter, #format, #values)))
    }
    pub fn error_kind_expr<'a>(
        ident: &Ident,
        attrs: impl Iterator<Item = &'a Attribute>,
        additional_data: Vec<Expr>,
    ) -> Result<TokenStream> {
        let Some(args) = Self::get_error_attr("ErrorKind", attrs)? else {
            let display_name = Self::get_ident_label(ident);
            return Ok(quote!({
                write!(__ErrorCode_Formatter, #display_name)
                #(?; #additional_data)*
            }));
        };

        let format = &args.format;
        let values = &args.values;
        Ok(quote!(write!(__ErrorCode_Formatter, #format, #values)))
    }
}

// =============================================================================
// TRAIT IMPLS
// =============================================================================

// -----------------------------------------------------------------------------
impl Parse for ErrorFmt {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        Ok(Self {
            format: input.parse()?,
            values: if input.is_empty() {
                Punctuated::new()
            } else {
                input.parse::<Token![,]>()?;
                Punctuated::parse_terminated(input)?
            },
        })
    }
}
