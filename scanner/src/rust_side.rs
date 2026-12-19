/*
 Reads a Rust source file with syn and reports what is marked to cross.

 syn discards ordinary comments, so each marker line is first rewritten, in a
 private copy of the text, into an attribute that takes the same line:
 `#[interop]` or `#[interop(object)]`. An attribute belongs to the item below
 it, which is exactly what the marker means, so the parser settles which item
 each marker is attached to and line numbers stay as they were.
*/

use crate::marker::{marker_in, Marker, MarkerLine};
use crate::model::{Field, Function, Object, Scan, Struct};
use quote::ToTokens;
use std::collections::BTreeSet;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{FnArg, GenericArgument, ImplItem, Item, Pat, PathArguments, ReturnType, Type, TypeParamBound, Visibility};

const ATTRIBUTE: &str = "interop";

pub fn scan(file: &str, module: &str, text: &str, scan: &mut Scan) {
    if let Err(error) = syn::parse_file(text) {
        scan.report(file, line_of(error.span()), format!("this is not valid Rust: {error}"));
        return;
    }

    let marked = with_markers_as_attributes(file, text, scan);
    let parsed = match syn::parse_file(&marked.text) {
        Ok(parsed) => parsed,
        Err(error) => {
            let line = marked.last_marker_at_or_before(line_of(error.span()));
            scan.report(file, line, "`// @interop` has to sit directly above the declaration it marks");
            return;
        }
    };

    let mut reader = Reader { file, module, scan, claimed: BTreeSet::new(), objects: Vec::new() };
    reader.read(&parsed);
    reader.report_markers_nobody_claimed(&parsed);
    reader.finish();
}

// ---------------------------------------------------------------------------
// Markers
// ---------------------------------------------------------------------------

struct MarkedText {
    text: String,
    marker_lines: Vec<usize>,
}

impl MarkedText {
    fn last_marker_at_or_before(&self, line: usize) -> usize {
        let earlier = self.marker_lines.iter().rev().find(|marker_line| **marker_line <= line);
        *earlier.or(self.marker_lines.first()).unwrap_or(&line)
    }
}

fn with_markers_as_attributes(file: &str, text: &str, scan: &mut Scan) -> MarkedText {
    let mut marker_lines = Vec::new();
    let mut rewritten = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let indentation = &line[..line.len() - line.trim_start().len()];
        match marker_in(line) {
            MarkerLine::NotAMarker => rewritten.push(line.to_string()),
            MarkerLine::Unknown(options) => {
                scan.report(file, index + 1, format!("`// @interop {options}` is not a marker this tool knows"));
                rewritten.push(line.to_string());
            }
            MarkerLine::Marker(marker) => {
                marker_lines.push(index + 1);
                let options = if marker == Marker::Object { "(object)" } else { "" };
                rewritten.push(format!("{indentation}#[{ATTRIBUTE}{options}]"));
            }
        }
    }
    MarkedText { text: rewritten.join("\n"), marker_lines }
}

/* The marker an item carries, with the line it was written on. */
fn marker_on(attributes: &[syn::Attribute]) -> Option<(Marker, usize)> {
    let attribute = attributes.iter().find(|attribute| attribute.path().is_ident(ATTRIBUTE))?;
    let marker = if matches!(attribute.meta, syn::Meta::Path(_)) { Marker::Plain } else { Marker::Object };
    Some((marker, line_of(attribute.span())))
}

struct MarkerLines(Vec<usize>);

impl<'ast> Visit<'ast> for MarkerLines {
    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        if attribute.path().is_ident(ATTRIBUTE) {
            self.0.push(line_of(attribute.span()));
        }
    }
}

fn line_of(span: proc_macro2::Span) -> usize {
    span.start().line
}

// ---------------------------------------------------------------------------
// Reading the items of one file
// ---------------------------------------------------------------------------

struct Reader<'a> {
    file: &'a str,
    module: &'a str,
    scan: &'a mut Scan,
    claimed: BTreeSet<usize>,
    objects: Vec<Object>,
}

/* A function as written, before deciding whether it is free, a method or a constructor. */
struct Written {
    receiver: Option<String>,
    function: Function,
    line: usize,
}

impl Reader<'_> {
    fn read(&mut self, parsed: &syn::File) {
        self.read_structs(parsed);
        for item in &parsed.items {
            match item {
                Item::Fn(function) => self.read_free_function(function),
                Item::Impl(block) => self.read_impl_block(block),
                _ => {}
            }
        }
    }

    fn problem(&mut self, line: usize, message: impl Into<String>) {
        self.scan.report(self.file, line, message);
    }

    /* Structs come first, so an `impl` block may appear before the object it belongs to. */
    fn read_structs(&mut self, parsed: &syn::File) {
        for item in &parsed.items {
            let Item::Struct(declared) = item else { continue };
            let Some((marker, line)) = marker_on(&declared.attrs) else { continue };
            self.claimed.insert(line);
            let name = declared.ident.unraw().to_string();
            if !declared.generics.params.is_empty() {
                self.problem(line, format!("`{name}` is generic; a struct that crosses needs concrete types"));
            } else if marker == Marker::Object {
                self.objects.push(self.new_object(name, line));
            } else {
                self.read_value_struct(declared, name, line);
            }
        }
    }

    fn new_object(&self, name: String, line: usize) -> Object {
        Object {
            declared_at: (self.file.to_string(), line),
            module: self.module.to_string(),
            name,
            constructors: Vec::new(),
            methods: Vec::new(),
        }
    }

    fn read_value_struct(&mut self, declared: &syn::ItemStruct, name: String, line: usize) {
        let syn::Fields::Named(named) = &declared.fields else {
            self.problem(line, format!("`{name}` needs named fields to cross to Swift"));
            return;
        };
        let fields: Vec<Field> = named
            .named
            .iter()
            .filter(|field| !matches!(field.vis, Visibility::Inherited))
            .filter_map(|field| Some(Field { name: field.ident.as_ref()?.unraw().to_string(), type_name: spelled(&field.ty) }))
            .collect();
        if fields.is_empty() {
            self.problem(line, format!("`{name}` has no `pub` fields to share with Swift"));
            return;
        }
        let declared_at = (self.file.to_string(), line);
        self.scan.structs.push(Struct { declared_at, module: self.module.to_string(), name, fields });
    }

    fn read_free_function(&mut self, function: &syn::ItemFn) {
        let Some((marker, line)) = marker_on(&function.attrs) else { return };
        self.claimed.insert(line);
        if marker == Marker::Object {
            self.problem(line, "`// @interop object` marks a struct; a function takes plain `// @interop`");
            return;
        }
        let Some(written) = self.written(&function.vis, &function.sig, line) else { return };
        if written.receiver.is_some() {
            self.problem(line, format!("`{}` takes `self` but is not inside an `impl` block", written.function.name));
            return;
        }
        self.scan.functions.push(written.function);
    }

    fn read_impl_block(&mut self, block: &syn::ItemImpl) {
        let marked: Vec<(&syn::ImplItemFn, usize)> = block
            .items
            .iter()
            .filter_map(|item| match item {
                ImplItem::Fn(function) => marker_on(&function.attrs).map(|(_, line)| (function, line)),
                _ => None,
            })
            .collect();
        for (_, line) in &marked {
            self.claimed.insert(*line);
        }
        let Some((_, first_line)) = marked.first() else { return };

        let owner = spelled(&block.self_ty);
        if let Some(refusal) = self.refusal_for_impl_of(&owner, block) {
            self.problem(*first_line, refusal);
            return;
        }
        for (function, line) in marked {
            if let Some(written) = self.written(&function.vis, &function.sig, line) {
                self.place_in_object(&owner, written);
            }
        }
    }

    fn refusal_for_impl_of(&self, owner: &str, block: &syn::ItemImpl) -> Option<String> {
        if block.trait_.is_some() {
            return Some(format!("functions cross from a type's own `impl {owner}` block, not from a trait implementation"));
        }
        if !block.generics.params.is_empty() {
            return Some(format!("`impl` blocks with generic parameters cannot cross; `{owner}` needs concrete types"));
        }
        if !self.objects.iter().any(|object| object.name == owner) {
            return Some(format!("`{owner}` is not marked `// @interop object`, so its functions cannot cross"));
        }
        None
    }

    /*
     A function taking `&self` is a method and one returning `Self` is a
     constructor. Swift may call an object from any thread, so `&mut self`
     is refused here and not left for the compiler to explain.
    */
    fn place_in_object(&mut self, owner: &str, mut written: Written) {
        let name = written.function.name.clone();
        let returns = written.function.returns.clone();
        let makes_the_object = returns == "Self" || returns == owner;
        let refusal = match written.receiver.as_deref() {
            Some("&self") | None if returns.starts_with("Result<Self") || returns.starts_with(&format!("Result<{owner},")) => {
                Some(format!("`{name}` is a constructor that can fail; those cannot cross yet"))
            }
            Some("&self") => None,
            Some(receiver) => Some(format!(
                "`{name}` takes `{receiver}`. Swift may call an object from any thread, so its methods \
                 take `&self`; keep changing state behind a Mutex or an atomic"
            )),
            None if makes_the_object && written.function.is_async => {
                Some(format!("`{name}` is an async constructor; those cannot cross yet"))
            }
            None if makes_the_object => None,
            None => Some(format!(
                "`{name}` is neither a method taking `&self` nor a constructor returning `Self`"
            )),
        };
        if let Some(refusal) = refusal {
            self.problem(written.line, refusal);
            return;
        }

        let object = self.objects.iter_mut().find(|object| object.name == owner).expect("checked by the caller");
        if written.receiver.is_some() {
            object.methods.push(written.function);
        } else {
            written.function.returns = "Self".to_string();
            object.constructors.push(written.function);
        }
    }

    fn written(&mut self, visibility: &Visibility, signature: &syn::Signature, line: usize) -> Option<Written> {
        let name = signature.ident.unraw().to_string();
        if let Some(refusal) = refusal_for_signature(&name, visibility, signature) {
            self.problem(line, refusal);
            return None;
        }

        let mut receiver = None;
        let mut parameters = Vec::new();
        for input in &signature.inputs {
            match input {
                FnArg::Receiver(found) => receiver = Some(spelled_receiver(found)),
                FnArg::Typed(typed) => match plain_name_of(&typed.pat) {
                    Some(parameter) => parameters.push(Field { name: parameter, type_name: spelled(&typed.ty) }),
                    None => {
                        self.problem(line, format!("`{name}` has a parameter written as a pattern; give it a plain name"));
                        return None;
                    }
                },
            }
        }

        let returns = match &signature.output {
            ReturnType::Default => "()".to_string(),
            ReturnType::Type(_, returned) => spelled(returned),
        };
        let function = Function {
            module: self.module.to_string(),
            name,
            parameters,
            returns,
            is_async: signature.asyncness.is_some(),
        };
        Some(Written { receiver, function, line })
    }

    fn report_markers_nobody_claimed(&mut self, parsed: &syn::File) {
        let mut all = MarkerLines(Vec::new());
        all.visit_file(parsed);
        for line in all.0 {
            if !self.claimed.contains(&line) {
                self.problem(
                    line,
                    "`// @interop` marks a `pub fn`, a `pub struct`, or a function inside an `impl` block, \
                     written directly in the file; nothing like that follows this one",
                );
            }
        }
    }

    fn finish(self) {
        self.scan.objects.extend(self.objects);
    }
}

fn refusal_for_signature(name: &str, visibility: &Visibility, signature: &syn::Signature) -> Option<String> {
    let generic = signature.generics.type_params().next().is_some() || signature.generics.const_params().next().is_some();
    if matches!(visibility, Visibility::Inherited) {
        return Some(format!("`{name}` has to be `pub` for the generated glue to call it"));
    }
    if generic {
        return Some(format!("`{name}` is generic; a function that crosses needs concrete types"));
    }
    if signature.unsafety.is_some() || signature.abi.is_some() || signature.variadic.is_some() {
        return Some(format!("`{name}` is unsafe or declares its own calling convention; the glue provides that part"));
    }
    None
}

fn plain_name_of(pattern: &Pat) -> Option<String> {
    match pattern {
        Pat::Ident(named) if named.subpat.is_none() && named.by_ref.is_none() => Some(named.ident.unraw().to_string()),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Spelling types one canonical way, so the same type always reads the same:
// `&[Point]`, `Vec<Point>`, `Box<dyn Listener>`, `Result<i32, MathError>`.
// ---------------------------------------------------------------------------

/* Paths under these roots are known by their last name alone: `crate::Point` is `Point`. */
const ROOTS_LEFT_OUT: &[&str] = &["crate", "std", "core", "alloc"];

/* The mirrored traits already promise these, so writing them changes nothing. */
const BOUNDS_LEFT_OUT: &[&str] = &["Send", "Sync"];

fn spelled(written: &Type) -> String {
    match written {
        Type::Paren(inner) => spelled(&inner.elem),
        Type::Group(inner) => spelled(&inner.elem),
        Type::Tuple(tuple) => format!("({})", tuple.elems.iter().map(spelled).collect::<Vec<_>>().join(", ")),
        Type::Reference(reference) => {
            let mutable = if reference.mutability.is_some() { "mut " } else { "" };
            format!("&{mutable}{}", spelled(&reference.elem))
        }
        Type::Slice(slice) => format!("[{}]", spelled(&slice.elem)),
        Type::TraitObject(object) => format!("dyn {}", spelled_bounds(&object.bounds)),
        Type::Path(path) if path.qself.is_none() => spelled_path(&path.path),
        other => other.to_token_stream().to_string(),
    }
}

fn spelled_bounds(bounds: &syn::punctuated::Punctuated<TypeParamBound, syn::Token![+]>) -> String {
    bounds
        .iter()
        .filter_map(|bound| match bound {
            TypeParamBound::Trait(named) => Some(spelled_path(&named.path)),
            _ => None,
        })
        .filter(|name| !BOUNDS_LEFT_OUT.contains(&name.as_str()))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn spelled_path(path: &syn::Path) -> String {
    let segments: Vec<String> = path.segments.iter().map(spelled_segment).collect();
    let under_known_root = segments.len() > 1 && ROOTS_LEFT_OUT.contains(&segments[0].as_str());
    if under_known_root {
        return segments.last().cloned().unwrap_or_default();
    }
    segments.join("::")
}

fn spelled_segment(segment: &syn::PathSegment) -> String {
    let name = segment.ident.unraw().to_string();
    match &segment.arguments {
        PathArguments::None => name,
        PathArguments::Parenthesized(arguments) => format!("{name}{}", arguments.to_token_stream()),
        PathArguments::AngleBracketed(arguments) => {
            let inner: Vec<String> = arguments.args.iter().filter_map(spelled_argument).collect();
            if inner.is_empty() { name } else { format!("{name}<{}>", inner.join(", ")) }
        }
    }
}

/* Lifetimes are left out: `&'a str` and `&str` are the same thing to Swift. */
fn spelled_argument(argument: &GenericArgument) -> Option<String> {
    match argument {
        GenericArgument::Lifetime(_) => None,
        GenericArgument::Type(written) => Some(spelled(written)),
        other => Some(other.to_token_stream().to_string()),
    }
}

fn spelled_receiver(receiver: &syn::Receiver) -> String {
    if receiver.colon_token.is_some() {
        return format!("self: {}", spelled(&receiver.ty));
    }
    let reference = if receiver.reference.is_some() { "&" } else { "" };
    let mutable = if receiver.mutability.is_some() { "mut " } else { "" };
    format!("{reference}{mutable}self")
}
