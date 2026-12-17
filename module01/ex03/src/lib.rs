//! module01/ex03 — lifetimes

/// The longer of the two (first on tie).
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    // O resultado pode vir de a ou de b. O 'a liga a referência
    // devolvida ao período em que ambas as referências são válidas.
    // len() mede em bytes. Com >=, a ganha em caso de empate.
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

/// Text between the first pair of double quotes.
pub fn extract_quoted(s: &str) -> Option<&str> {
    // split_once divide na primeira aspa. O _ ignora o texto anterior.
    // Se split_once devolver None, o ? devolve None logo aqui.
    let (_, after_opening_quote) = s.split_once('"')?;

    // Divide na próxima aspa e fica só com o texto antes dela.
    // Se faltar a aspa de fecho, o ? também devolve None.
    let (quoted, _) = after_opening_quote.split_once('"')?;
    Some(quoted)
}

/// Walks a line token by token, without allocating.
pub struct Tokenizer<'a> {
    // Referência à parte do texto original que ainda falta ler.
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        // No início, ainda temos toda a linha por ler.
        Self { rest: input }
    }

    /// Next whitespace-separated token.
    pub fn next_token(&mut self) -> Option<&'a str> {
        // rest() dá-nos o texto restante sem espaços em branco no início.
        let input = self.rest();
        if input.is_empty() {
            return None;
        }

        // Procura o primeiro espaço em branco, como um espaço ou um tab.
        // Se não encontrar nenhum, a palavra vai até ao fim do texto.
        let end = input.find(char::is_whitespace).unwrap_or(input.len());

        // split_at devolve duas referências ao texto original:
        // uma antes de end e outra a partir de end.
        let (token, remaining) = input.split_at(end);

        // Guarda o resto para a próxima chamada. É por isso que
        // next_token precisa de &mut self.
        self.rest = remaining;

        // O 'a liga a palavra ao texto original, por isso podemos
        // continuar a usá-la depois de chamar next_token outra vez.
        Some(token)
    }

    /// What is left, without leading whitespace.
    pub fn rest(&self) -> &'a str {
        // trim_start devolve uma fatia sem espaços em branco no início.
        self.rest.trim_start()
    }
}