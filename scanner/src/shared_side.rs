/*
 Reads a shared section: plain data declared once for both languages.

     struct Size {
         width: f64
         height: f64
     }

 Fields are separated by line breaks or commas, and a type may be spelled the
 Rust way (f64) or the Swift way (Double).
*/

use crate::model::{rust_spelling_of, Field, Scan, SharedStruct};

#[derive(Clone, PartialEq, Debug)]
enum Token {
    Word(String),
    Open,
    Close,
    Colon,
    Comma,
    Stray(char),
}

struct Placed {
    token: Token,
    line: usize,
}

pub fn scan(file: &str, text: &str, scan: &mut Scan) {
    let mut reader = Reader { tokens: tokens_in(text), next: 0, last_line: 1 };
    while reader.has_more() {
        match reader.shared_struct() {
            Ok((line, name, fields)) => {
                scan.shared.push(SharedStruct { declared_at: (file.to_string(), line), name, fields })
            }
            Err((line, message)) => {
                scan.report(file, line, message);
                return;
            }
        }
    }
}

fn tokens_in(text: &str) -> Vec<Placed> {
    let mut tokens = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        let mut characters = code.chars().peekable();
        while let Some(&character) = characters.peek() {
            let token = if character.is_alphanumeric() || character == '_' {
                let mut word = String::new();
                while let Some(&letter) = characters.peek().filter(|c| c.is_alphanumeric() || **c == '_') {
                    word.push(letter);
                    characters.next();
                }
                Token::Word(word)
            } else {
                characters.next();
                match character {
                    '{' => Token::Open,
                    '}' => Token::Close,
                    ':' => Token::Colon,
                    ',' => Token::Comma,
                    space if space.is_whitespace() => continue,
                    other => Token::Stray(other),
                }
            };
            tokens.push(Placed { token, line: index + 1 });
        }
    }
    tokens
}

type Failure = (usize, String);

struct Reader {
    tokens: Vec<Placed>,
    next: usize,
    last_line: usize,
}

impl Reader {
    fn has_more(&self) -> bool {
        self.next < self.tokens.len()
    }

    fn take(&mut self) -> Option<Token> {
        let placed = self.tokens.get(self.next)?;
        self.next += 1;
        self.last_line = placed.line;
        Some(placed.token.clone())
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.next).map(|placed| &placed.token)
    }

    fn failure(&self, message: impl Into<String>) -> Failure {
        (self.last_line, message.into())
    }

    fn word(&mut self, expected: &str) -> Result<String, Failure> {
        match self.take() {
            Some(Token::Word(word)) => Ok(word),
            Some(Token::Stray(character)) => Err(self.failure(format!("`{character}` does not belong in a shared section"))),
            _ => Err(self.failure(format!("expected {expected} in the shared section"))),
        }
    }

    fn expect(&mut self, wanted: Token, description: &str) -> Result<(), Failure> {
        match self.take() {
            Some(token) if token == wanted => Ok(()),
            _ => Err(self.failure(format!("expected {description} in the shared section"))),
        }
    }

    /* One struct: the line it starts on, its name and its fields. */
    fn shared_struct(&mut self) -> Result<(usize, String, Vec<Field>), Failure> {
        let keyword = self.word("`struct`")?;
        let line = self.last_line;
        if keyword != "struct" {
            return Err(self.failure(format!("a shared section holds only structs, not `{keyword}`")));
        }
        let name = self.word("the struct's name")?;
        self.expect(Token::Open, "`{`")?;

        let mut fields: Vec<Field> = Vec::new();
        while self.peek() != Some(&Token::Close) {
            let field = self.field(&name)?;
            if fields.iter().any(|earlier| earlier.name == field.name) {
                return Err(self.failure(format!("shared struct {name} declares `{}` twice", field.name)));
            }
            fields.push(field);
            if self.peek() == Some(&Token::Comma) {
                self.take();
            }
        }
        self.expect(Token::Close, "`}`")?;

        if fields.is_empty() {
            return Err(self.failure(format!("shared struct {name} has no fields")));
        }
        Ok((line, name, fields))
    }

    fn field(&mut self, struct_name: &str) -> Result<Field, Failure> {
        if !self.has_more() {
            return Err(self.failure(format!("shared struct {struct_name} is missing its closing `}}`")));
        }
        let name = self.word("a field name")?;
        self.expect(Token::Colon, &format!("`:` after the field `{name}`"))?;
        let type_name = self.word(&format!("a type for the field `{name}`"))?;
        Ok(Field { name, type_name: rust_spelling_of(&type_name) })
    }
}
