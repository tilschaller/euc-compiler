use std::process::exit;

#[derive(Debug)]
pub enum Keywords {
    Void, // void
    Int,  // int
    UInt, // uint
}

impl Keywords {
    pub fn as_str(&self) -> &'static str {
        match self {
            Keywords::Void => "void",
            Keywords::Int => "int",
            Keywords::UInt => "uint",
        }
    }

    pub fn iter() -> impl Iterator<Item = Keywords> {
        [Keywords::Void, Keywords::Int, Keywords::UInt].into_iter()
    }
}

#[derive(Debug)]
pub enum Constants {
    SignedInt(i64),
    UnsignedInt(u64),
}

#[derive(Debug)]
pub enum Punctuators {
    LeftRoundBracket,
    RightRoundBracket,
    Semicolon,
    LeftCurlyBracket,
    RightCurlyBracket,
    Equals,
}

#[derive(Debug)]
pub enum Tokens<'a> {
    Keyword(Keywords),
    Identifier(&'a str),
    Constant(Constants),
    Punctuator(Punctuators),
}

pub struct Lexer<'a> {
    stream: &'a str,
    current: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(stream: &'a str) -> Self {
        Self {
            stream: stream,
            current: 0,
        }
    }

    // takes the next character from the stream
    // can also return whitespaces
    fn next_char(&mut self) -> Option<char> {
        let c = self.stream.chars().skip(self.current).next()?;

        self.current += 1;

        Some(c)
    }

    // returns the next character that is not a whitespace
    fn get_char(&mut self) -> Option<char> {
        loop {
            let c = self.next_char()?;
            if !c.is_whitespace() {
                return Some(c);
            }
        }
    }

    // takes a char but decreases current again
    fn peek_char(&mut self) -> Option<char> {
        let c = self.get_char()?;

        self.current -= 1;

        Some(c)
    }

    // checks if the next bytes matches the word provided
    // does not advance current
    fn word_matches(&mut self, word: &str) -> bool {
        let rest = &self.stream[self.current..];

        rest.starts_with(word)
    }

    fn advance_word(&mut self, word: &str) {
        self.current += word.len();
    }

    fn advance_number(&mut self) {
        self.current += self
            .stream[self.current..]
            .char_indices()
            .take_while(|(_, c)| c.is_ascii_digit())
            .last()
            .map_or(0, |(i, c)| i + c.len_utf8());
    }

    fn advance_next_whitespace(&mut self) -> &'a str {
        let count = self
            .stream
            .char_indices()
            .take_while(|(_, c)| !c.is_whitespace())
            .last()
            .map_or(0, |(i, c)| i + c.len_utf8());

        let ret = &self.stream[self.current..self.current + count];
        self.current += count;
        ret
    }

    // get the next token
    pub fn next_token(&mut self) -> Option<Tokens<'a>> {
        let c = self.peek_char()?;

        // first try to match to punctuators
        let punctuator = match c {
            '(' => Some(Punctuators::LeftRoundBracket),
            ')' => Some(Punctuators::RightRoundBracket),
            ';' => Some(Punctuators::Semicolon),
            '}' => Some(Punctuators::RightCurlyBracket),
            '{' => Some(Punctuators::LeftCurlyBracket),
            '=' => Some(Punctuators::Equals),
            _ => None,
        };

        if let Some(p) = punctuator {
            let _ = self.get_char();
            return Some(Tokens::Punctuator(p));
        }

        // then try to match the keywords
        for kw in Keywords::iter() {
            let word = kw.as_str();
            if self.word_matches(word) {
                self.advance_word(word);
                return Some(Tokens::Keyword(kw));
            }
        }

        // the try to match constants
        let constant = match c {
            '-' | '+' => Some(Constants::SignedInt(0 as i64)),
            '#' => Some(Constants::UnsignedInt(0 as u64)),
            _ => None,
        };

        if let Some(cons) = constant {
            let _ = self.get_char();
            let save_current = self.current;
            self.advance_number();
            let cons = match cons {
                Constants::SignedInt(_) => Constants::SignedInt(
                    self.stream[save_current..self.current]
                        .parse::<i64>()
                        .unwrap_or_else(|err| {
                            eprintln!(
                                "ERROR: LEXER: Parsing signed int at offset {current}: {err}",
                                current = self.current
                            );
                            exit(1);
                        })
                        * if c == '-' { -1 } else { 1 },
                ),
                Constants::UnsignedInt(_) => Constants::UnsignedInt(
                    self.stream[save_current..self.current]
                        .parse::<u64>()
                        .unwrap_or_else(|err| {
                            eprintln!(
                                "ERROR: LEXER: Parsing unsigned int at offset {current}: {err}",
                                current = self.current
                            );
                            exit(1);
                        }),
                ),
            };
            return Some(Tokens::Constant(cons));
        }

        // nothing matches, just return as name
        Some(Tokens::Identifier(self.advance_next_whitespace()))
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Tokens<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}
