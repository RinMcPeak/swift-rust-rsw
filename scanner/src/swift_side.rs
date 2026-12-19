/*
 Reads a Swift source file with tree-sitter and reports what is marked to cross.

 Unlike syn, tree-sitter keeps comments in the tree, so a marker is found as a
 comment and the declaration it marks is simply the next thing beside it.

 In this grammar an enum is a `class_declaration` whose `declaration_kind` is
 `enum`, and the field called `name` holds both identifiers and types; the two
 are told apart by the kind of node found there.
*/

use crate::marker::{marker_in, Marker, MarkerLine};
use crate::model::{rust_spelling_of, Enum, Method, MethodParameter, Protocol, Scan};
use tree_sitter::{Node, Parser};

const IDENTIFIER: &str = "simple_identifier";

pub fn scan(file: &str, text: &str, scan: &mut Scan) {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_swift::LANGUAGE.into())
        .expect("the Swift grammar was built for this version of tree-sitter");
    let Some(tree) = parser.parse(text, None) else {
        scan.report(file, 1, "this file could not be read as Swift");
        return;
    };

    let mut reader = Reader { file, text, scan };
    for comment in comments_under(tree.root_node()) {
        reader.read_marker(comment);
    }
}

fn comments_under<'tree>(root: Node<'tree>) -> Vec<Node<'tree>> {
    let mut comments = Vec::new();
    let mut waiting = vec![root];
    while let Some(node) = waiting.pop() {
        if node.kind() == "comment" {
            comments.push(node);
        }
        waiting.extend(children_of(node).into_iter().map(|(_, child)| child));
    }
    comments.sort_by_key(|comment| comment.start_byte());
    comments
}

/* Every child of a node, named or not, with the field it sits in. */
fn children_of<'tree>(node: Node<'tree>) -> Vec<(Option<&'tree str>, Node<'tree>)> {
    (0..node.child_count())
        .filter_map(|index| Some((node.field_name_for_child(index), node.child(index)?)))
        .collect()
}

struct Reader<'a> {
    file: &'a str,
    text: &'a str,
    scan: &'a mut Scan,
}

impl<'a> Reader<'a> {
    fn text_of(&self, node: Node) -> &'a str {
        &self.text[node.byte_range()]
    }

    fn name_in(&self, node: Node) -> String {
        self.text_of(node).trim_matches('`').to_string()
    }

    fn problem(&mut self, node: Node, message: impl Into<String>) {
        self.scan.report(self.file, line_of(node), message);
    }

    fn read_marker(&mut self, comment: Node) {
        let marker = match marker_in(self.text_of(comment)) {
            MarkerLine::NotAMarker => return,
            MarkerLine::Marker(marker) => marker,
            MarkerLine::Unknown(options) => {
                self.problem(comment, format!("`// @interop {options}` is not a marker this tool knows"));
                return;
            }
        };
        match self.refusal_for_marker(comment, marker) {
            Some(refusal) => self.problem(comment, refusal),
            None => self.read_declaration(comment, marked_by(comment).expect("checked while looking for a refusal")),
        }
    }

    fn refusal_for_marker(&self, comment: Node, marker: Marker) -> Option<String> {
        let line_start = self.text[..comment.start_byte()].rfind('\n').map_or(0, |newline| newline + 1);
        if !self.text[line_start..comment.start_byte()].trim().is_empty() {
            return Some("`// @interop` has to be on a line of its own, above what it marks".into());
        }
        if marker == Marker::Object {
            return Some("`// @interop object` marks a Rust struct; in Swift, write plain `// @interop`".into());
        }
        if comment.parent().is_some_and(|parent| parent.kind() != "source_file") {
            return Some("only declarations at the top level of a file can cross, not ones nested in another type".into());
        }
        if marked_by(comment).is_none() {
            return Some("`// @interop` has nothing below it to mark".into());
        }
        None
    }

    fn read_declaration(&mut self, comment: Node, declaration: Node) {
        if declaration.has_error() {
            self.problem(comment, "the declaration below this marker has a syntax error; swiftc will say where");
            return;
        }
        match (declaration.kind(), self.kind_declared_by(declaration)) {
            ("class_declaration", Some("enum")) => self.read_enum(declaration),
            ("protocol_declaration", _) => self.read_protocol(declaration),
            _ => self.problem(comment, "in Swift, `// @interop` marks an enum or a protocol; this is neither"),
        }
    }

    fn kind_declared_by(&self, declaration: Node) -> Option<&'a str> {
        declaration.child_by_field_name("declaration_kind").map(|keyword| self.text_of(keyword))
    }

    // -----------------------------------------------------------------------
    // Enums
    // -----------------------------------------------------------------------

    fn read_enum(&mut self, declaration: Node) {
        let Some(name) = declaration.child_by_field_name("name").map(|name| self.name_in(name)) else { return };
        if has_child_of_kind(declaration, "type_parameters") {
            self.problem(declaration, format!("enum {name} is generic; an enum that crosses needs concrete types"));
            return;
        }
        let Some(body) = declaration.child_by_field_name("body") else { return };

        let mut cases = Vec::new();
        for (_, entry) in children_of(body).into_iter().filter(|(_, child)| child.kind() == "enum_entry") {
            if entry.child_by_field_name("data_contents").is_some() {
                self.problem(entry, format!("enum {name} has a case with a payload; only payload-free enums can cross so far"));
                return;
            }
            cases.extend(self.names_in(entry));
        }
        if cases.is_empty() {
            self.problem(declaration, format!("enum {name} has no cases"));
            return;
        }

        let declared_at = (self.file.to_string(), line_of(declaration));
        let conformances = self.conformances_of(declaration);
        self.scan.enums.push(Enum { declared_at, name, cases, conformances });
    }

    fn names_in(&self, node: Node) -> Vec<String> {
        children_of(node)
            .into_iter()
            .filter(|(field, child)| *field == Some("name") && child.kind() == IDENTIFIER)
            .map(|(_, child)| self.name_in(child))
            .collect()
    }

    fn conformances_of(&self, declaration: Node) -> Vec<String> {
        children_of(declaration)
            .into_iter()
            .filter(|(_, child)| child.kind() == "inheritance_specifier")
            .map(|(_, specifier)| self.text_of(specifier).trim().to_string())
            .collect()
    }

    // -----------------------------------------------------------------------
    // Protocols
    // -----------------------------------------------------------------------

    fn read_protocol(&mut self, declaration: Node) {
        let Some(name) = declaration.child_by_field_name("name").map(|name| self.name_in(name)) else { return };
        let Some(body) = declaration.child_by_field_name("body") else { return };

        let mut methods = Vec::new();
        let requirements = children_of(body).into_iter().filter(|(_, child)| child.kind() == "protocol_function_declaration");
        for (_, requirement) in requirements {
            match self.method_from(requirement, &name) {
                Some(method) => methods.push(method),
                None => return,
            }
        }
        if methods.is_empty() {
            self.problem(declaration, format!("protocol {name} requires no methods, so there is nothing for Rust to call"));
            return;
        }

        let declared_at = (self.file.to_string(), line_of(declaration));
        self.scan.protocols.push(Protocol { declared_at, name, methods });
    }

    fn method_from(&mut self, requirement: Node, protocol: &str) -> Option<Method> {
        let name = self.names_in(requirement).into_iter().next()?;
        if let Some(refusal) = self.refusal_for_requirement(requirement, protocol, &name) {
            self.problem(requirement, refusal);
            return None;
        }

        let children = children_of(requirement);
        let parameters = children
            .iter()
            .filter(|(_, child)| child.kind() == "parameter")
            .map(|(_, parameter)| self.parameter_from(*parameter))
            .collect::<Option<Vec<_>>>()?;
        let returns = children
            .iter()
            .find(|(field, child)| *field == Some("name") && child.kind() != IDENTIFIER)
            .map_or("()".to_string(), |(_, returned)| self.type_in(*returned));
        Some(Method { name, parameters, returns })
    }

    fn refusal_for_requirement(&self, requirement: Node, protocol: &str, name: &str) -> Option<String> {
        let place = format!("{protocol}.{name}");
        let kinds: Vec<&str> = children_of(requirement).iter().map(|(_, child)| child.kind()).collect();
        let modifiers = children_of(requirement)
            .into_iter()
            .find(|(_, child)| child.kind() == "modifiers")
            .map_or("", |(_, modifiers)| self.text_of(modifiers));

        if kinds.contains(&"async") || kinds.contains(&"throws") || kinds.contains(&"rethrows") {
            return Some(format!("{place} is async or can throw; protocol methods like that cannot cross yet"));
        }
        if kinds.contains(&"type_parameters") {
            return Some(format!("{place} is generic; a protocol method that crosses needs concrete types"));
        }
        if modifiers.contains("static") || modifiers.contains("class") {
            return Some(format!("{place} is static; Rust can only call methods on a value"));
        }
        if modifiers.contains("mutating") {
            return Some(format!("{place} is mutating; Rust is only lent the value, so it cannot change it in place"));
        }
        None
    }

    /*
     `at x: Double` has the label `at`, `x: Double` is labelled by its own
     name, and `_ x: Double` has no label at all.
    */
    fn parameter_from(&self, parameter: Node) -> Option<MethodParameter> {
        let children = children_of(parameter);
        let name = self.names_in(parameter).into_iter().next()?;
        let written_label = parameter.child_by_field_name("external_name").map(|label| self.name_in(label));
        let label = match written_label.as_deref() {
            Some("_") => None,
            Some(label) => Some(label.to_string()),
            None => Some(name.clone()),
        };
        let type_name = children
            .iter()
            .find(|(field, child)| *field == Some("name") && child.kind() != IDENTIFIER)
            .map(|(_, written)| self.type_in(*written))?;
        Some(MethodParameter { label, name, type_name })
    }

    fn type_in(&self, written: Node) -> String {
        let compact: String = self.text_of(written).split_whitespace().collect::<Vec<_>>().join(" ");
        rust_spelling_of(&compact)
    }
}

/* The declaration a marker applies to: the next thing beside it that is not another comment. */
fn marked_by<'tree>(comment: Node<'tree>) -> Option<Node<'tree>> {
    let mut next = comment.next_named_sibling();
    while let Some(node) = next {
        if node.kind() != "comment" && node.kind() != "multiline_comment" {
            return Some(node);
        }
        next = node.next_named_sibling();
    }
    None
}

fn has_child_of_kind(node: Node, kind: &str) -> bool {
    children_of(node).iter().any(|(_, child)| child.kind() == kind)
}

fn line_of(node: Node) -> usize {
    node.start_position().row + 1
}
