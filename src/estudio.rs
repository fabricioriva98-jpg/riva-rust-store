//! Estúdio Rust: tudo roda **dentro** da RRS, sem terminal, sem compilador e sem outro programa.
//!
//! - Arquivos do projeto: listar, abrir, salvar, criar pasta/arquivo, copiar e mover (nunca apaga
//!   nem sobrescreve).
//! - Conferência de sintaxe com o `syn` (a biblioteca que lê código Rust, MIT/Apache): aponta
//!   linha e coluna de chave faltando, `;` esquecido etc. Não confere tipos (isso só o compilador).
//! - Projeto Cargo criado gravando os arquivos (sem `cargo new`) e dependência adicionada editando
//!   o `Cargo.toml` com o `toml_edit` (mantém comentários e ordem).
//! - Calculadora de expressões feita aqui (sem biblioteca de terceiros).

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

/// Maior arquivo que o editor abre.
pub const MAX_ARQUIVO: u64 = 2 * 1024 * 1024;

// ─── Arquivos ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub nome: String,
    pub caminho: PathBuf,
    pub pasta: bool,
    pub tamanho: u64,
}

/// Pastas primeiro, depois arquivos, em ordem alfabética (sem diferenciar maiúsculas).
pub fn listar(pasta: &Path) -> Result<Vec<Entrada>> {
    let mut v: Vec<Entrada> = std::fs::read_dir(pasta)
        .with_context(|| format!("não foi possível abrir {}", pasta.display()))?
        .flatten()
        .map(|e| {
            let meta = e.metadata().ok();
            Entrada {
                nome: e.file_name().to_string_lossy().to_string(),
                caminho: e.path(),
                pasta: meta.as_ref().is_some_and(|m| m.is_dir()),
                tamanho: meta.map(|m| m.len()).unwrap_or(0),
            }
        })
        .collect();
    v.sort_by(|a, b| b.pasta.cmp(&a.pasta).then_with(|| a.nome.to_lowercase().cmp(&b.nome.to_lowercase())));
    Ok(v)
}

/// Lê um arquivo de texto (até 2 MB; recusa binário).
pub fn ler_texto(caminho: &Path) -> Result<String> {
    let meta = std::fs::metadata(caminho).with_context(|| format!("{} não existe", caminho.display()))?;
    if meta.len() > MAX_ARQUIVO {
        bail!("{} tem mais de 2 MB; o editor da RRS abre só arquivos menores", caminho.display());
    }
    let bytes = std::fs::read(caminho)?;
    if bytes.iter().take(8192).any(|b| *b == 0) {
        bail!("{} parece um arquivo binário (não é texto)", caminho.display());
    }
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

/// Grava o texto (cria as pastas que faltarem).
pub fn salvar(caminho: &Path, texto: &str) -> Result<()> {
    if let Some(pai) = caminho.parent() {
        std::fs::create_dir_all(pai)?;
    }
    std::fs::write(caminho, texto).with_context(|| format!("não foi possível salvar {}", caminho.display()))
}

/// Nome simples de arquivo ou pasta: sem `..`, sem barra e sem caracteres que o Windows recusa.
pub fn nome_valido(nome: &str) -> Result<()> {
    let n = nome.trim();
    if n.is_empty() || n == "." || n == ".." {
        bail!("digite um nome");
    }
    if n.chars().any(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()) {
        bail!("o nome não pode ter / \\ : * ? \" < > |");
    }
    Ok(())
}

pub fn criar_pasta(pai: &Path, nome: &str) -> Result<PathBuf> {
    nome_valido(nome)?;
    let p = pai.join(nome.trim());
    if p.exists() {
        bail!("{} já existe", p.display());
    }
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

pub fn criar_arquivo(pai: &Path, nome: &str) -> Result<PathBuf> {
    nome_valido(nome)?;
    let p = pai.join(nome.trim());
    if p.exists() {
        bail!("{} já existe", p.display());
    }
    std::fs::write(&p, b"")?;
    Ok(p)
}

/// Copia um arquivo para outro nome na mesma pasta (a RRS não sobrescreve).
pub fn copiar(origem: &Path, novo_nome: &str) -> Result<PathBuf> {
    nome_valido(novo_nome)?;
    if !origem.is_file() {
        bail!("só arquivos são copiados por aqui");
    }
    let destino = origem.with_file_name(novo_nome.trim());
    if destino.exists() {
        bail!("{} já existe (a RRS não sobrescreve)", destino.display());
    }
    std::fs::copy(origem, &destino)?;
    Ok(destino)
}

/// Renomeia arquivo ou pasta na mesma pasta (a RRS não sobrescreve).
pub fn renomear(origem: &Path, novo_nome: &str) -> Result<PathBuf> {
    nome_valido(novo_nome)?;
    let destino = origem.with_file_name(novo_nome.trim());
    if destino.exists() {
        bail!("{} já existe (a RRS não sobrescreve)", destino.display());
    }
    std::fs::rename(origem, &destino)?;
    Ok(destino)
}

/// Sobe as pastas até achar um `Cargo.toml` (raiz do projeto).
pub fn raiz_do_projeto(pasta: &Path) -> Option<PathBuf> {
    pasta.ancestors().find(|p| p.join("Cargo.toml").is_file()).map(Path::to_path_buf)
}

/// Linguagem para o realce de cores pelo nome do arquivo.
pub fn linguagem(caminho: Option<&Path>) -> &'static str {
    match caminho.and_then(|p| p.extension()).and_then(|e| e.to_str()).map(str::to_lowercase).as_deref() {
        Some("toml") => "toml",
        Some("rs") | None => "rs",
        _ => "txt",
    }
}

// ─── Conferência de sintaxe ────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroSintaxe {
    /// Começa em 1.
    pub linha: usize,
    /// Começa em 1.
    pub coluna: usize,
    pub mensagem: String,
}

/// Lê o código como Rust (sem compilar). Pega erros de escrita, não de tipos.
pub fn conferir_rust(codigo: &str) -> Result<(), ErroSintaxe> {
    syn::parse_file(codigo).map(|_| ()).map_err(|e| {
        let inicio = e.span().start();
        ErroSintaxe { linha: inicio.line.max(1), coluna: inicio.column + 1, mensagem: traduzir_erro_syn(&e.to_string()) }
    })
}

/// As mensagens mais comuns do `syn` em português (as outras ficam como vieram).
fn traduzir_erro_syn(m: &str) -> String {
    const TROCAS: &[(&str, &str)] = &[
        ("expected `;`", "faltou `;`"),
        ("expected `}`", "faltou fechar com `}`"),
        ("expected `)`", "faltou fechar com `)`"),
        ("expected `]`", "faltou fechar com `]`"),
        ("unexpected end of input", "o código terminou antes da hora (falta fechar algo?)"),
        ("cannot parse string into token stream", "texto entre aspas ou comentário sem fechar"),
        ("lex error", "texto entre aspas ou comentário sem fechar"),
        ("expected identifier", "esperava um nome (identificador)"),
        ("expected expression", "esperava uma expressão"),
        ("expected type", "esperava um tipo"),
        ("unexpected token", "símbolo inesperado"),
    ];
    for (en, pt) in TROCAS {
        if m.starts_with(en) {
            return format!("{pt} ({m})");
        }
    }
    m.to_string()
}

/// Confere se o texto é TOML válido (Cargo.toml).
pub fn conferir_toml(texto: &str) -> Result<(), String> {
    texto.parse::<toml_edit::DocumentMut>().map(|_| ()).map_err(|e| e.to_string().trim().to_string())
}

// ─── Projeto Cargo ─────────────────────────────────────────────────────────

/// Mesmas regras do `cargo new` para o nome do pacote.
pub fn validar_nome_projeto(nome: &str) -> Result<()> {
    let n = nome.trim();
    if n.is_empty() {
        bail!("digite o nome do projeto");
    }
    if !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        bail!("use só letras sem acento, números, - e _");
    }
    if n.starts_with(|c: char| c.is_ascii_digit()) {
        bail!("o nome não pode começar com número");
    }
    const RESERVADAS: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
        "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "test", "core", "std",
    ];
    if RESERVADAS.contains(&n) {
        bail!("`{n}` é palavra reservada do Rust; escolha outro nome");
    }
    Ok(())
}

/// Cria `nome/Cargo.toml`, `src/main.rs` (ou `lib.rs`) e `.gitignore`, como o `cargo new`.
pub fn criar_projeto(pasta_mae: &Path, nome: &str, binario: bool) -> Result<PathBuf> {
    validar_nome_projeto(nome)?;
    let nome = nome.trim();
    let raiz = pasta_mae.join(nome);
    if raiz.exists() {
        bail!("{} já existe", raiz.display());
    }
    std::fs::create_dir_all(raiz.join("src"))?;
    std::fs::write(
        raiz.join("Cargo.toml"),
        format!("[package]\nname = \"{nome}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n"),
    )?;
    std::fs::write(raiz.join(".gitignore"), "/target\n")?;
    if binario {
        std::fs::write(raiz.join("src").join("main.rs"), "fn main() {\n    println!(\"Olá, mundo!\");\n}\n")?;
    } else {
        std::fs::write(
            raiz.join("src").join("lib.rs"),
            "pub fn somar(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn soma() {\n        assert_eq!(somar(2, 2), 4);\n    }\n}\n",
        )?;
    }
    Ok(raiz)
}

/// Dependências da seção `[dependencies]`: (nome, versão ou descrição).
pub fn dependencias(cargo_toml: &str) -> Vec<(String, String)> {
    let Ok(doc) = cargo_toml.parse::<toml_edit::DocumentMut>() else { return Vec::new() };
    let Some(deps) = doc.get("dependencies").and_then(|d| d.as_table_like()) else { return Vec::new() };
    deps.iter()
        .map(|(k, v)| {
            let versao = v
                .as_str()
                .map(str::to_string)
                .or_else(|| v.as_table_like().and_then(|t| t.get("version")).and_then(|x| x.as_str()).map(str::to_string))
                .unwrap_or_else(|| "(caminho/git)".into());
            (k.to_string(), versao)
        })
        .collect()
}

/// Põe `nome = "versão"` em `[dependencies]` (atualiza a versão se já existir). Mantém o resto do arquivo.
pub fn adicionar_dependencia(cargo_toml: &str, nome: &str, versao: &str) -> Result<String> {
    if !crate::crates_io::is_valid_crate_name(nome) {
        bail!("nome de crate inválido: {nome}");
    }
    let mut doc: toml_edit::DocumentMut = cargo_toml.parse().context("o Cargo.toml tem erro de escrita")?;
    if doc.get("dependencies").is_none() {
        doc["dependencies"] = toml_edit::table();
    }
    let deps = doc["dependencies"].as_table_like_mut().context("[dependencies] não é uma tabela")?;
    match deps.get_mut(nome) {
        Some(item) if item.as_table_like().is_some() => {
            item.as_table_like_mut().expect("tabela").insert("version", toml_edit::value(versao));
        }
        _ => {
            deps.insert(nome, toml_edit::value(versao));
        }
    }
    Ok(doc.to_string())
}

// ─── Calculadora ───────────────────────────────────────────────────────────

/// Calcula uma expressão: + - * / % ^ (ou **), parênteses, 0x/0b/0o, `1_000`, `1e3`,
/// constantes (pi, e, tau) e funções (sqrt, abs, sin, cos, tan, ln, log10, log2, exp,
/// floor, ceil, round, min, max, pow).
pub fn calcular(expr: &str) -> Result<f64, String> {
    let tokens = tokenizar(expr)?;
    if tokens.is_empty() {
        return Err("digite uma conta, por exemplo (2 + 3) * 4".into());
    }
    let mut p = Parser { t: tokens, i: 0 };
    let v = p.soma()?;
    if p.i < p.t.len() {
        return Err(format!("sobrou algo depois de {}", p.descrever(p.i.saturating_sub(1))));
    }
    if !v.is_finite() {
        return Err("o resultado não é um número finito".into());
    }
    Ok(v)
}

/// Resultado legível; inteiros também em hexadecimal e binário.
pub fn formatar_resultado(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 9_007_199_254_740_992.0 {
        let i = v as i64;
        if i >= 0 {
            format!("{i}   (0x{i:X} · 0b{i:b})")
        } else {
            format!("{i}")
        }
    } else {
        let s = format!("{v:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Nome(String),
    Op(char),
    Abre,
    Fecha,
    Virgula,
}

fn tokenizar(s: &str) -> Result<Vec<Tok>, String> {
    let c: Vec<char> = s.chars().collect();
    let mut v = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() || (ch == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let base = match (ch, c.get(i + 1)) {
                ('0', Some('x' | 'X')) => 16,
                ('0', Some('b' | 'B')) => 2,
                ('0', Some('o' | 'O')) => 8,
                _ => 10,
            };
            if base != 10 {
                i += 2;
                let ini = i;
                while i < c.len() && (c[i].is_digit(base) || c[i] == '_') {
                    i += 1;
                }
                let txt: String = c[ini..i].iter().filter(|x| **x != '_').collect();
                let n = i64::from_str_radix(&txt, base).map_err(|_| format!("número inválido na base {base}"))?;
                v.push(Tok::Num(n as f64));
            } else {
                let ini = i;
                while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' || c[i] == '_') {
                    i += 1;
                }
                if i < c.len() && (c[i] == 'e' || c[i] == 'E') && c.get(i + 1).is_some_and(|d| d.is_ascii_digit() || *d == '-' || *d == '+') {
                    i += 2;
                    while i < c.len() && c[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let txt: String = c[ini..i].iter().filter(|x| **x != '_').collect();
                v.push(Tok::Num(txt.parse().map_err(|_| format!("número inválido: {txt}"))?));
            }
        } else if ch.is_alphabetic() || ch == '_' {
            let ini = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            v.push(Tok::Nome(c[ini..i].iter().collect::<String>().to_lowercase()));
        } else {
            i += 1;
            v.push(match ch {
                '*' if c.get(i) == Some(&'*') => {
                    i += 1;
                    Tok::Op('^')
                }
                '+' | '-' | '*' | '/' | '%' | '^' => Tok::Op(ch),
                '×' => Tok::Op('*'),
                '÷' => Tok::Op('/'),
                '(' => Tok::Abre,
                ')' => Tok::Fecha,
                ',' | ';' => Tok::Virgula,
                outro => return Err(format!("símbolo desconhecido: {outro}")),
            });
        }
    }
    Ok(v)
}

struct Parser {
    t: Vec<Tok>,
    i: usize,
}

impl Parser {
    fn ver(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn descrever(&self, i: usize) -> String {
        match self.t.get(i) {
            Some(Tok::Num(n)) => n.to_string(),
            Some(Tok::Nome(n)) => n.clone(),
            Some(Tok::Op(o)) => o.to_string(),
            Some(Tok::Abre) => "(".into(),
            Some(Tok::Fecha) => ")".into(),
            Some(Tok::Virgula) => ",".into(),
            None => "o fim".into(),
        }
    }
    fn soma(&mut self) -> Result<f64, String> {
        let mut v = self.produto()?;
        while let Some(Tok::Op(o @ ('+' | '-'))) = self.ver().cloned() {
            self.i += 1;
            let d = self.produto()?;
            v = if o == '+' { v + d } else { v - d };
        }
        Ok(v)
    }
    fn produto(&mut self) -> Result<f64, String> {
        let mut v = self.unario()?;
        while let Some(Tok::Op(o @ ('*' | '/' | '%'))) = self.ver().cloned() {
            self.i += 1;
            let d = self.unario()?;
            if (o == '/' || o == '%') && d == 0.0 {
                return Err("divisão por zero".into());
            }
            v = match o {
                '*' => v * d,
                '/' => v / d,
                _ => v % d,
            };
        }
        Ok(v)
    }
    fn unario(&mut self) -> Result<f64, String> {
        match self.ver() {
            Some(Tok::Op('-')) => {
                self.i += 1;
                Ok(-self.unario()?)
            }
            Some(Tok::Op('+')) => {
                self.i += 1;
                self.unario()
            }
            _ => self.potencia(),
        }
    }
    fn potencia(&mut self) -> Result<f64, String> {
        let base = self.primario()?;
        if let Some(Tok::Op('^')) = self.ver() {
            self.i += 1;
            let exp = self.unario()?; // associa à direita: 2^3^2 = 2^9
            return Ok(base.powf(exp));
        }
        Ok(base)
    }
    fn primario(&mut self) -> Result<f64, String> {
        let tok = self.ver().cloned().ok_or("a conta terminou antes da hora")?;
        self.i += 1;
        match tok {
            Tok::Num(n) => Ok(n),
            Tok::Abre => {
                let v = self.soma()?;
                match self.ver() {
                    Some(Tok::Fecha) => {
                        self.i += 1;
                        Ok(v)
                    }
                    _ => Err("faltou fechar o parêntese".into()),
                }
            }
            Tok::Nome(n) => {
                if let Some(Tok::Abre) = self.ver() {
                    self.i += 1;
                    let mut args = Vec::new();
                    if !matches!(self.ver(), Some(Tok::Fecha)) {
                        loop {
                            args.push(self.soma()?);
                            match self.ver() {
                                Some(Tok::Virgula) => self.i += 1,
                                _ => break,
                            }
                        }
                    }
                    if !matches!(self.ver(), Some(Tok::Fecha)) {
                        return Err(format!("faltou fechar o parêntese de {n}("));
                    }
                    self.i += 1;
                    funcao(&n, &args)
                } else {
                    match n.as_str() {
                        "pi" | "π" => Ok(std::f64::consts::PI),
                        "e" => Ok(std::f64::consts::E),
                        "tau" => Ok(std::f64::consts::TAU),
                        _ => Err(format!("não conheço `{n}` (constantes: pi, e, tau)")),
                    }
                }
            }
            outro => Err(format!("não esperava {}", match outro {
                Tok::Op(o) => o.to_string(),
                Tok::Fecha => ")".into(),
                _ => ",".into(),
            })),
        }
    }
}

fn funcao(nome: &str, a: &[f64]) -> Result<f64, String> {
    let um = |f: fn(f64) -> f64| -> Result<f64, String> {
        match a {
            [x] => Ok(f(*x)),
            _ => Err(format!("{nome}() recebe 1 número")),
        }
    };
    match nome {
        "sqrt" | "raiz" => match a {
            [x] if *x < 0.0 => Err("raiz de número negativo".into()),
            _ => um(f64::sqrt),
        },
        "abs" => um(f64::abs),
        "sin" | "sen" => um(f64::sin),
        "cos" => um(f64::cos),
        "tan" => um(f64::tan),
        "ln" => um(f64::ln),
        "log10" | "log" => um(f64::log10),
        "log2" => um(f64::log2),
        "exp" => um(f64::exp),
        "floor" => um(f64::floor),
        "ceil" => um(f64::ceil),
        "round" => um(f64::round),
        "min" | "max" if !a.is_empty() => Ok(a.iter().copied().fold(a[0], if nome == "min" { f64::min } else { f64::max })),
        "pow" => match a {
            [b, e] => Ok(b.powf(*e)),
            _ => Err("pow() recebe 2 números: pow(base, expoente)".into()),
        },
        _ => Err(format!("não conheço a função {nome}()")),
    }
}

// ─── Modelos de código ─────────────────────────────────────────────────────

pub struct Modelo {
    pub nome: &'static str,
    pub codigo: &'static str,
}

/// Modelos só com a biblioteca padrão (abrem no editor como arquivo novo).
pub const MODELOS: &[Modelo] = &[
    Modelo { nome: "Olá, mundo", codigo: "fn main() {\n    let nome = \"Rust\";\n    println!(\"Olá, {nome}!\");\n}\n" },
    Modelo {
        nome: "Funções e controle de fluxo",
        codigo: r#"fn eh_primo(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn classificar(nota: f64) -> &'static str {
    match nota {
        n if n >= 9.0 => "excelente",
        n if n >= 7.0 => "aprovado",
        n if n >= 5.0 => "recuperação",
        _ => "reprovado",
    }
}

fn main() {
    let primos: Vec<u32> = (1..=50).filter(|n| eh_primo(*n)).collect();
    println!("Primos até 50: {primos:?}");

    for nota in [9.5, 7.2, 5.0, 3.8] {
        println!("{nota:>4} → {}", classificar(nota));
    }
}
"#,
    },
    Modelo {
        nome: "Structs, impl e traits",
        codigo: r#"use std::fmt;

trait Area {
    fn area(&self) -> f64;
}

#[derive(Debug, Clone, Copy)]
struct Retangulo {
    largura: f64,
    altura: f64,
}

struct Circulo {
    raio: f64,
}

impl Area for Retangulo {
    fn area(&self) -> f64 {
        self.largura * self.altura
    }
}

impl Area for Circulo {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.raio * self.raio
    }
}

impl fmt::Display for Retangulo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}×{}", self.largura, self.altura)
    }
}

fn main() {
    let r = Retangulo { largura: 3.0, altura: 4.0 };
    let formas: Vec<Box<dyn Area>> = vec![Box::new(r), Box::new(Circulo { raio: 1.5 })];
    println!("Retângulo {r} ({r:?})");
    for (i, f) in formas.iter().enumerate() {
        println!("Forma {i}: área = {:.2}", f.area());
    }
    let total: f64 = formas.iter().map(|f| f.area()).sum();
    println!("Área total: {total:.2}");
}
"#,
    },
    Modelo {
        nome: "Enums e match",
        codigo: r#"#[derive(Debug)]
enum Comando {
    Andar { x: i32, y: i32 },
    Falar(String),
    Parar,
}

fn executar(c: &Comando, posicao: &mut (i32, i32)) {
    match c {
        Comando::Andar { x, y } => {
            posicao.0 += x;
            posicao.1 += y;
            println!("Andou para {posicao:?}");
        }
        Comando::Falar(texto) => println!("Disse: {texto}"),
        Comando::Parar => println!("Parou."),
    }
}

fn main() {
    let mut posicao = (0, 0);
    let roteiro = vec![
        Comando::Andar { x: 2, y: 1 },
        Comando::Falar("Olá!".to_string()),
        Comando::Andar { x: -1, y: 3 },
        Comando::Parar,
    ];
    for c in &roteiro {
        executar(c, &mut posicao);
    }
    if let Some(Comando::Falar(t)) = roteiro.get(1) {
        println!("O segundo comando foi uma fala: {t}");
    }
}
"#,
    },
    Modelo {
        nome: "Erros com Result e ?",
        codigo: r#"use std::num::ParseIntError;

#[derive(Debug)]
enum ErroIdade {
    NaoENumero(ParseIntError),
    ForaDoLimite(u32),
}

impl From<ParseIntError> for ErroIdade {
    fn from(e: ParseIntError) -> Self {
        ErroIdade::NaoENumero(e)
    }
}

fn ler_idade(texto: &str) -> Result<u32, ErroIdade> {
    let idade: u32 = texto.trim().parse()?; // o ? converte o erro com From
    if idade > 130 {
        return Err(ErroIdade::ForaDoLimite(idade));
    }
    Ok(idade)
}

fn main() {
    for entrada in ["27", " 42 ", "abc", "200"] {
        match ler_idade(entrada) {
            Ok(i) => println!("{entrada:?} → {i} anos"),
            Err(ErroIdade::NaoENumero(e)) => println!("{entrada:?} → não é número ({e})"),
            Err(ErroIdade::ForaDoLimite(i)) => println!("{entrada:?} → {i} está fora do limite"),
        }
    }
}
"#,
    },
    Modelo {
        nome: "Coleções e iteradores",
        codigo: r#"use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    let texto = "o rato roeu a roupa do rei de roma o rato fugiu";

    // Contagem de palavras com HashMap + entry
    let mut contagem: HashMap<&str, usize> = HashMap::new();
    for palavra in texto.split_whitespace() {
        *contagem.entry(palavra).or_insert(0) += 1;
    }

    // Ordena por frequência (e depois alfabeticamente)
    let mut ranking: Vec<_> = contagem.iter().collect();
    ranking.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("Mais frequentes: {:?}", &ranking[..3]);

    // Palavras únicas com HashSet
    let unicas: HashSet<_> = texto.split_whitespace().collect();
    println!("{} palavras, {} diferentes", texto.split_whitespace().count(), unicas.len());

    // Agrupa pela primeira letra com BTreeMap (fica em ordem)
    let mut por_letra: BTreeMap<char, Vec<&str>> = BTreeMap::new();
    for p in unicas {
        por_letra.entry(p.chars().next().unwrap()).or_default().push(p);
    }
    for (letra, palavras) in &mut por_letra {
        palavras.sort();
        println!("{letra}: {palavras:?}");
    }

    // Encadeando iteradores
    let soma_dos_quadrados_pares: u32 = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).sum();
    println!("Soma dos quadrados pares de 1 a 10: {soma_dos_quadrados_pares}");
}
"#,
    },
    Modelo {
        nome: "Ownership e empréstimos",
        codigo: r#"fn tamanho(texto: &str) -> usize {
    texto.chars().count() // só pega emprestado: quem chamou continua dono
}

fn gritar(texto: &mut String) {
    *texto = texto.to_uppercase(); // empréstimo mutável
}

fn consumir(texto: String) -> String {
    format!("{texto}!") // recebe a posse e devolve um valor novo
}

fn main() {
    let mut frase = String::from("ownership em rust");
    println!("{} letras", tamanho(&frase));

    gritar(&mut frase);
    println!("{frase}");

    let copia = frase.clone(); // cópia explícita da memória
    let nova = consumir(frase); // `frase` foi movida aqui
    // println!("{frase}"); // erro: valor movido
    println!("{copia} → {nova}");

    let numeros = vec![3, 1, 4, 1, 5];
    let maior = numeros.iter().max();
    println!("Maior: {maior:?} (o vetor ainda é usável: {numeros:?})");
}
"#,
    },
    Modelo {
        nome: "Threads e canais",
        codigo: r#"use std::sync::{mpsc, Arc, Mutex};
use std::thread;

fn main() {
    // Canal: várias threads mandam, a principal recebe
    let (tx, rx) = mpsc::channel();
    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            let soma: u64 = (1..=1_000_000u64).filter(|n| n % 3 == id).sum();
            tx.send((id, soma)).unwrap();
        });
    }
    drop(tx); // fecha o canal quando as threads terminarem
    for (id, soma) in rx {
        println!("thread {id}: soma = {soma}");
    }

    // Estado compartilhado com Arc<Mutex<_>>
    let contador = Arc::new(Mutex::new(0));
    let alcas: Vec<_> = (0..8)
        .map(|_| {
            let c = Arc::clone(&contador);
            thread::spawn(move || {
                for _ in 0..1000 {
                    *c.lock().unwrap() += 1;
                }
            })
        })
        .collect();
    for a in alcas {
        a.join().unwrap();
    }
    println!("Contador final: {}", contador.lock().unwrap());
}
"#,
    },
    Modelo {
        nome: "Arquivos (ler e escrever)",
        codigo: r#"use std::fs;
use std::io::{self, BufRead, BufReader, Write};

fn main() -> io::Result<()> {
    let caminho = std::env::temp_dir().join("anotacoes_rrs.txt");

    // Escreve linhas
    let mut arq = fs::File::create(&caminho)?;
    for (i, t) in ["comprar café", "estudar ownership", "testar o Estúdio"].iter().enumerate() {
        writeln!(arq, "{}. {t}", i + 1)?;
    }

    // Lê linha por linha
    let leitor = BufReader::new(fs::File::open(&caminho)?);
    for linha in leitor.lines() {
        println!("→ {}", linha?);
    }

    let tudo = fs::read_to_string(&caminho)?;
    println!("{} bytes em {}", tudo.len(), caminho.display());
    Ok(())
}
"#,
    },
    Modelo {
        nome: "Jogo de adivinhação",
        codigo: r#"use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

fn numero_secreto() -> u32 {
    // Sem crates: usa o relógio como semente simples
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    nanos % 100 + 1
}

fn main() {
    let secreto = numero_secreto();
    println!("Adivinhe o número entre 1 e 100!");
    let mut tentativas = 0;
    loop {
        let mut palpite = String::new();
        io::stdin().read_line(&mut palpite).expect("falha ao ler");
        let palpite: u32 = match palpite.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Digite um número.");
                continue;
            }
        };
        tentativas += 1;
        match palpite.cmp(&secreto) {
            std::cmp::Ordering::Less => println!("Maior!"),
            std::cmp::Ordering::Greater => println!("Menor!"),
            std::cmp::Ordering::Equal => {
                println!("Acertou em {tentativas} tentativas!");
                break;
            }
        }
    }
}
"#,
    },
    Modelo {
        nome: "Busca binária e ordenação",
        codigo: r#"fn busca_binaria<T: Ord>(lista: &[T], alvo: &T) -> Option<usize> {
    let (mut ini, mut fim) = (0, lista.len());
    while ini < fim {
        let meio = ini + (fim - ini) / 2;
        match lista[meio].cmp(alvo) {
            std::cmp::Ordering::Less => ini = meio + 1,
            std::cmp::Ordering::Greater => fim = meio,
            std::cmp::Ordering::Equal => return Some(meio),
        }
    }
    None
}

fn bubble_sort<T: PartialOrd>(v: &mut [T]) {
    for i in 0..v.len() {
        let mut trocou = false;
        for j in 0..v.len() - 1 - i {
            if v[j] > v[j + 1] {
                v.swap(j, j + 1);
                trocou = true;
            }
        }
        if !trocou {
            break;
        }
    }
}

fn main() {
    let mut v = vec![42, 7, 19, 3, 88, 23, 56, 11];
    bubble_sort(&mut v);
    println!("Ordenado: {v:?}");
    for alvo in [23, 50] {
        match busca_binaria(&v, &alvo) {
            Some(i) => println!("{alvo} está na posição {i}"),
            None => println!("{alvo} não está na lista"),
        }
    }
    // A biblioteca padrão já tem as duas coisas:
    assert_eq!(v.binary_search(&23), Ok(busca_binaria(&v, &23).unwrap()));
}
"#,
    },
    Modelo {
        nome: "Árvore binária (Box)",
        codigo: r#"#[derive(Debug)]
struct No {
    valor: i32,
    esq: Option<Box<No>>,
    dir: Option<Box<No>>,
}

impl No {
    fn novo(valor: i32) -> Self {
        No { valor, esq: None, dir: None }
    }

    fn inserir(&mut self, v: i32) {
        let lado = if v < self.valor { &mut self.esq } else { &mut self.dir };
        match lado {
            Some(no) => no.inserir(v),
            None => *lado = Some(Box::new(No::novo(v))),
        }
    }

    fn em_ordem(&self, saida: &mut Vec<i32>) {
        if let Some(e) = &self.esq {
            e.em_ordem(saida);
        }
        saida.push(self.valor);
        if let Some(d) = &self.dir {
            d.em_ordem(saida);
        }
    }

    fn altura(&self) -> usize {
        let h = |n: &Option<Box<No>>| n.as_ref().map_or(0, |n| n.altura());
        1 + h(&self.esq).max(h(&self.dir))
    }
}

fn main() {
    let mut raiz = No::novo(50);
    for v in [30, 70, 20, 40, 60, 80, 35] {
        raiz.inserir(v);
    }
    let mut ordem = Vec::new();
    raiz.em_ordem(&mut ordem);
    println!("Em ordem: {ordem:?}");
    println!("Altura: {}", raiz.altura());
}
"#,
    },
    Modelo {
        nome: "Argumentos da linha de comando",
        codigo: r#"use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("Uso: programa <números...>   ex.: programa 3 8 15");
        return;
    }
    let mut numeros = Vec::new();
    for a in &args {
        match a.parse::<f64>() {
            Ok(n) => numeros.push(n),
            Err(_) => eprintln!("ignorado: {a} não é número"),
        }
    }
    if numeros.is_empty() {
        return;
    }
    let soma: f64 = numeros.iter().sum();
    let media = soma / numeros.len() as f64;
    let max = numeros.iter().cloned().fold(f64::MIN, f64::max);
    println!("soma = {soma}, média = {media:.2}, maior = {max}");
}
"#,
    },
    Modelo {
        nome: "Testes automáticos",
        codigo: r#"/// Converte Celsius para Fahrenheit.
pub fn para_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

/// Inverte as palavras de uma frase.
pub fn inverter_palavras(frase: &str) -> String {
    frase.split_whitespace().rev().collect::<Vec<_>>().join(" ")
}

fn main() {
    println!("100 °C = {} °F", para_fahrenheit(100.0));
    println!("{}", inverter_palavras("rust é legal"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ponto_de_ebulicao() {
        assert_eq!(para_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn inverte_tres_palavras() {
        assert_eq!(inverter_palavras("a b c"), "c b a");
    }

    #[test]
    #[should_panic]
    fn indice_fora_do_vetor_entra_em_panico() {
        let v: Vec<i32> = Vec::new();
        let _ = v[0];
    }
}
"#,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn pasta_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rrs-estudio-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn todos_os_modelos_tem_sintaxe_valida() {
        assert!(MODELOS.len() >= 12);
        for m in MODELOS {
            assert!(conferir_rust(m.codigo).is_ok(), "modelo {}: {:?}", m.nome, conferir_rust(m.codigo));
            assert!(m.codigo.contains("fn main()"), "{}", m.nome);
        }
    }

    #[test]
    fn sintaxe_aponta_linha_e_coluna() {
        let e = conferir_rust("fn main() {\n    let x = 1\n    println!(\"{x}\");\n}\n").unwrap_err();
        assert_eq!(e.linha, 3, "{e:?}");
        assert!(e.mensagem.contains("faltou `;`"), "{e:?}");
        let e = conferir_rust("fn main() {\n    let s = \"sem fechar;\n}\n").unwrap_err();
        assert!(e.linha >= 1);
        assert!(conferir_rust("fn main() {}").is_ok());
        assert!(conferir_toml("[package]\nname = \"x\"\n").is_ok());
        assert!(conferir_toml("[package\nname = 1").is_err());
    }

    #[test]
    fn cria_projeto_como_cargo_new_e_nao_sobrescreve() {
        let d = pasta_teste("proj");
        let raiz = criar_projeto(&d, "meu_app", true).unwrap();
        let toml = std::fs::read_to_string(raiz.join("Cargo.toml")).unwrap();
        assert!(toml.contains("name = \"meu_app\"") && toml.contains("edition = \"2021\""));
        assert!(conferir_rust(&std::fs::read_to_string(raiz.join("src/main.rs")).unwrap()).is_ok());
        assert!(criar_projeto(&d, "meu_app", true).is_err(), "não pode sobrescrever");
        let lib = criar_projeto(&d, "minha-lib", false).unwrap();
        assert!(lib.join("src/lib.rs").is_file());
        for ruim in ["", "1abc", "fn", "com espaço", "acentuação"] {
            assert!(validar_nome_projeto(ruim).is_err(), "{ruim}");
        }
        assert_eq!(raiz_do_projeto(&raiz.join("src")), Some(raiz.clone()));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn adiciona_dependencia_mantendo_o_arquivo() {
        let base = "# meu projeto\n[package]\nname = \"x\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = { version = \"1\", features = [\"derive\"] }\n";
        let t = adicionar_dependencia(base, "rand", "0.8.5").unwrap();
        assert!(t.starts_with("# meu projeto"), "{t}");
        assert!(t.contains("rand = \"0.8.5\""), "{t}");
        let t = adicionar_dependencia(&t, "serde", "1.0.200").unwrap();
        assert!(t.contains("features = [\"derive\"]") && t.contains("1.0.200"), "{t}");
        let deps = dependencias(&t);
        assert!(deps.contains(&("rand".to_string(), "0.8.5".to_string())));
        assert!(adicionar_dependencia("[package]\nname=\"x\"\n", "tokio", "1").unwrap().contains("[dependencies]"));
        assert!(adicionar_dependencia(base, "../mal", "1").is_err());
    }

    #[test]
    fn arquivos_sem_apagar_nem_sobrescrever() {
        let d = pasta_teste("arq");
        let a = criar_arquivo(&d, "a.rs").unwrap();
        salvar(&a, "fn main() {}").unwrap();
        assert_eq!(ler_texto(&a).unwrap(), "fn main() {}");
        assert!(criar_arquivo(&d, "a.rs").is_err());
        let b = copiar(&a, "b.rs").unwrap();
        assert!(copiar(&a, "b.rs").is_err());
        let c = renomear(&b, "c.rs").unwrap();
        assert!(!b.exists() && c.exists());
        assert!(renomear(&c, "a.rs").is_err(), "não sobrescreve");
        criar_pasta(&d, "sub").unwrap();
        assert!(criar_pasta(&d, "../fora").is_err());
        let l = listar(&d).unwrap();
        assert!(l[0].pasta && l[0].nome == "sub");
        std::fs::write(d.join("bin.dat"), [0u8, 1, 2]).unwrap();
        assert!(ler_texto(&d.join("bin.dat")).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn calculadora() {
        let c = |s: &str| calcular(s).unwrap();
        assert_eq!(c("2 + 2 * 10"), 22.0);
        assert_eq!(c("(2 + 2) * 10"), 40.0);
        assert_eq!(c("2 ^ 3 ^ 2"), 512.0);
        assert_eq!(c("2 ** 10"), 1024.0);
        assert_eq!(c("-3 + 5"), 2.0);
        assert_eq!(c("0xFF + 0b11 + 0o10 + 1_000"), 255.0 + 3.0 + 8.0 + 1000.0);
        assert_eq!(c("sqrt(16) + max(1, 7, 3)"), 11.0);
        assert_eq!(c("1e3 / 4"), 250.0);
        assert!((c("sin(pi / 2)") - 1.0).abs() < 1e-12);
        assert_eq!(c("17 % 5"), 2.0);
        assert!(calcular("1 / 0").unwrap_err().contains("divisão por zero"));
        assert!(calcular("2 +").is_err());
        assert!(calcular("(1 + 2").unwrap_err().contains("parêntese"));
        assert!(calcular("foo(2)").is_err());
        assert_eq!(formatar_resultado(255.0), "255   (0xFF · 0b11111111)");
        assert_eq!(formatar_resultado(0.5), "0.5");
    }
}
