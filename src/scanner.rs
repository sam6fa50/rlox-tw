pub(crate) use crate::token::{Token, TokenType};

#[derive(Debug)]
pub(crate) enum ScanError {
    UnknownCharacter(usize, char),
    InvalidNumber(usize),
}

pub struct Scanner {
    source: Vec<char>,
    tokens: Vec<Token>,
    line: usize,
    current: usize,
    start: usize,
}

impl Scanner {
    pub fn new(source: String) -> Self {
        Self {
            source: Vec::from(source.chars().collect::<Vec<char>>()),
            tokens: Vec::new(),
            line: 1,
            current: 0,
            start: 0,
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, ScanError> {
        while !self.is_at_end() {
            // Set the start pointer to the beginning of each entity that could be a token
            self.start = self.current;

            let c = self.advance();

            // Whitespace handling
            match c {
                ' ' | '\r' | '\t' => continue,
                '\n' => {
                    self.line += 1;
                    continue;
                }
                _ => {
                    let token = Token::new(self.scan_token(c)?, self.line);
                    self.tokens.push(token)
                }
            };
        }

        // Insert EOF to end for parsing
        self.tokens.push(Token::new(TokenType::Eof, self.line));

        // Return an Some 'Result' variant with the token data
        Ok(self.tokens.clone())
    }

    fn advance(&mut self) -> char {
        self.current += 1;
        self.source[self.current - 1] // Consume the last character (after advancing)
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }

        if self.source[self.current] != expected {
            return false;
        }

        // Only advance if we found the next character to match with the first character
        self.current += 1;

        true
    }

    fn peek(&self) -> char {
        // Return null character if at end of file
        if self.is_at_end() {
            return '\0';
        }

        self.source[self.current]
    }

    fn peek_next(&self) -> char {
        // Return null character if we're at end of file right now and there are no characters after
        if self.current + 1 >= self.source.len() {
            return '\0';
        }

        self.source[self.current + 1]
    }

    fn add_token(&mut self, token_type: TokenType) {
        self.tokens.push(Token::new(token_type, self.line));
    }

    fn scan_token(&mut self, c: char) -> Result<TokenType, ScanError> {
        match c {
            // Single character tokens
            '(' => Ok(TokenType::LeftParen),
            ')' => Ok(TokenType::RightParen),
            '{' => Ok(TokenType::LeftBrace),
            '}' => Ok(TokenType::RightBrace),
            ',' => Ok(TokenType::Comma),
            '.' => Ok(TokenType::Dot),
            '-' => Ok(TokenType::Minus),
            '+' => Ok(TokenType::Plus),
            ';' => Ok(TokenType::Semicolon),
            '*' => Ok(TokenType::Star),

            // Two character tokens
            '>' => {
                if self.peek() == '=' {
                    return Ok(TokenType::GreaterEqual);
                }

                Ok(TokenType::Greater)
            }

            '<' => {
                if self.peek() == '=' {
                    return Ok(TokenType::LessEqual);
                }

                Ok(TokenType::Less)
            }

            '!' => {
                if self.peek() == '=' {
                    return Ok(TokenType::BangEqual);
                }

                Ok(TokenType::Bang)
            }

            '=' => {
                if self.peek() == '=' {
                    return Ok(TokenType::EqualEqual);
                }

                Ok(TokenType::Equal)
            }

            // Operators with more complicated handling
            '/' => {
                if self.match_char('/') {
                    // This implicates beginning of a comment, so we peek until we hit new line or
                    // EOF
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                }

                Ok(TokenType::Slash)
            }

            '"' => Ok(self.string()),

            c if is_digit(c) => Ok(self.number()?),
            c if is_alpha(c) => Ok(self.identifier()),

            _ => Err(ScanError::UnknownCharacter(self.line, c)),
        }
    }

    fn number(&mut self) -> Result<TokenType, ScanError> {
        while is_digit(self.peek()) {
            self.advance();
        }

        if self.peek() == '.' && is_digit(self.peek_next()) {
            // To consume the fractional component
            self.advance();

            while is_digit(self.peek()) {
                self.advance();
            }
        }

        let value: f64 = self.source[self.start..self.current]
            .iter()
            .collect::<String>()
            .parse()
            .map_err(|_| ScanError::InvalidNumber(self.line))?;

        Ok(TokenType::NumberLiteral(value))
    }

    fn string(&mut self) -> TokenType {
        while self.peek() != '"' && !self.is_at_end() {
            // Parse multiline strings
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
        }

        if self.is_at_end() {
            crate::error(self.line, "Unterminated string.".into());
        }

        self.advance();

        let value: String = self.source[self.start + 1..self.current]
            .iter()
            .collect::<String>();

        TokenType::StringLiteral(value)
    }

    fn identifier(&mut self) -> TokenType {
        while is_alpha_numeric(self.peek()) {
            self.advance();
        }

        let value: String = self.source[self.start..self.current]
            .iter()
            .collect::<String>();

        let token_type: TokenType = match value.as_str() {
            "and" => TokenType::And,
            "class" => TokenType::Class,
            "else" => TokenType::Else,
            "false" => TokenType::False,
            "for" => TokenType::For,
            "fun" => TokenType::Fun,
            "if" => TokenType::If,
            "nil" => TokenType::Nil,
            "or" => TokenType::Or,
            "print" => TokenType::Print,
            "return" => TokenType::Return,
            "super" => TokenType::Super,
            "this" => TokenType::This,
            "true" => TokenType::True,
            "var" => TokenType::Var,
            "while" => TokenType::While,
            _ => TokenType::Identifier(value),
        };

        token_type
    }
}

fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

fn is_alpha(c: char) -> bool {
    c >= 'A' && c <= 'Z' || c >= 'a' && c <= 'z' || c == '_'
}

fn is_alpha_numeric(c: char) -> bool {
    is_digit(c) || is_alpha(c)
}
