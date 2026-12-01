//! Terminal próprio da RRS: um interpretador de comandos feito em Rust.
//!
//! Não abre PowerShell, cmd nem o Windows Terminal. Os comandos básicos (`cd`, `ls`, `cat`,
//! `mkdir`, `cp`, `mv`...) são feitos pela própria RRS; os programas (`cargo`, `git`, `rustc`,
//! o `.exe` do seu projeto) rodam direto, com a saída aparecendo ao vivo, entrada de texto
//! para o programa, botão Parar e `&&` para encadear comandos.
//!
//! Regras: a RRS não apaga arquivos por aqui (`rm` explica e não faz nada) e só roda `.exe`
//! achado no PATH (que já inclui o Rust e o Git portáteis) ou indicado por caminho.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

/// Quantas linhas de saída o terminal guarda (as mais antigas saem).
pub const MAX_LINHAS: usize = 5000;
const MAX_LARGURA: usize = 4000;
const MAX_CAT: u64 = 512 * 1024;

/// Programas que abririam o terminal do computador: este terminal não chama nenhum deles.
const SHELLS_DO_SISTEMA: &[&str] = &["powershell", "pwsh", "cmd", "wt", "bash", "sh", "wsl", "conhost"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Comando,
    Saida,
    Erro,
    Info,
}

#[derive(Debug, Clone)]
pub struct Linha {
    pub tipo: Tipo,
    pub texto: String,
}

struct Rodando {
    child: Child,
    stdin: Option<ChildStdin>,
    rx: Receiver<(Tipo, String)>,
    inicio: Instant,
    nome: String,
}

pub struct Shell {
    pub cwd: PathBuf,
    pub linhas: VecDeque<Linha>,
    pub historico: Vec<String>,
    fila: VecDeque<String>,
    rodando: Option<Rodando>,
    /// O último comando (ou algum do `&&`) falhou.
    pub falhou: bool,
}

impl Drop for Shell {
    fn drop(&mut self) {
        self.parar();
    }
}

impl Shell {
    pub fn new(cwd: PathBuf) -> Self {
        let mut s = Self {
            cwd,
            linhas: VecDeque::new(),
            historico: Vec::new(),
            fila: VecDeque::new(),
            rodando: None,
            falhou: false,
        };
        s.info("Terminal da RRS: comandos feitos pela própria RRS, sem PowerShell nem cmd. Digite ajuda.");
        s
    }

    pub fn rodando(&self) -> bool {
        self.rodando.is_some()
    }

    /// Nome do programa em execução (para o rótulo do campo de entrada).
    pub fn programa(&self) -> Option<&str> {
        self.rodando.as_ref().map(|r| r.nome.as_str())
    }

    fn push(&mut self, tipo: Tipo, texto: &str) {
        let mut t: String = texto.chars().filter(|c| *c != '\r').collect();
        if t.len() > MAX_LARGURA {
            let mut corte = MAX_LARGURA;
            while !t.is_char_boundary(corte) {
                corte -= 1;
            }
            t.truncate(corte);
            t.push_str(" …");
        }
        self.linhas.push_back(Linha { tipo, texto: t });
        while self.linhas.len() > MAX_LINHAS {
            self.linhas.pop_front();
        }
    }
    fn info(&mut self, t: &str) {
        self.push(Tipo::Info, t);
    }
    fn erro(&mut self, t: &str) {
        self.falhou = true;
        self.push(Tipo::Erro, t);
    }
    fn saida(&mut self, t: &str) {
        for l in t.lines() {
            self.push(Tipo::Saida, l);
        }
    }

    pub fn limpar(&mut self) {
        self.linhas.clear();
    }

    /// Roda uma linha digitada (ou um atalho fixo da tela).
    pub fn executar(&mut self, linha: &str) {
        let linha = linha.trim();
        if linha.is_empty() {
            return;
        }
        if self.rodando() {
            self.erro("Ainda há um programa rodando: use o campo para mandar texto a ele ou clique em Parar.");
            return;
        }
        self.falhou = false;
        self.push(Tipo::Comando, &format!("{}> {linha}", self.cwd.display()));
        if self.historico.last().map(String::as_str) != Some(linha) {
            self.historico.push(linha.to_string());
        }
        self.fila = dividir_e(linha).into();
        self.proximo();
    }

    fn proximo(&mut self) {
        while let Some(cmd) = self.fila.pop_front() {
            let args = tokens(&cmd);
            let Some(prog) = args.first().cloned() else { continue };
            match self.embutido(&prog.to_lowercase(), &args[1..]) {
                Some(Ok(())) => continue,
                Some(Err(e)) => {
                    self.erro(&e);
                    self.fila.clear();
                    return;
                }
                None => {}
            }
            if let Err(e) = self.iniciar(&prog, &args[1..]) {
                self.erro(&e);
                self.fila.clear();
            }
            return; // espera o programa terminar (ver `atualizar`)
        }
    }

    /// Comandos feitos pela própria RRS. `None` = não é embutido.
    fn embutido(&mut self, cmd: &str, args: &[String]) -> Option<Result<(), String>> {
        let r = match cmd {
            "ajuda" | "help" | "?" => {
                self.saida(AJUDA);
                Ok(())
            }
            "cd" => self.cd(args.first().map(String::as_str)),
            "pwd" => {
                let t = self.cwd.display().to_string();
                self.saida(&t);
                Ok(())
            }
            "ls" | "dir" => self.ls(args.iter().find(|a| !a.starts_with('-')).map(String::as_str)),
            "cat" | "type" => match args.first() {
                Some(a) => self.cat(a),
                None => Err("uso: cat <arquivo>".into()),
            },
            "echo" => {
                let t = args.join(" ");
                self.saida(&t);
                Ok(())
            }
            "mkdir" | "md" => match args.first() {
                Some(a) => std::fs::create_dir_all(self.caminho(a)).map_err(|e| format!("mkdir: {e}")),
                None => Err("uso: mkdir <pasta>".into()),
            },
            "touch" => match args.first() {
                Some(a) => {
                    let p = self.caminho(a);
                    if p.exists() {
                        Ok(())
                    } else {
                        std::fs::write(&p, b"").map_err(|e| format!("touch: {e}"))
                    }
                }
                None => Err("uso: touch <arquivo>".into()),
            },
            "cp" | "copy" => match args {
                [a, b] => self.cp(a, b),
                _ => Err("uso: cp <origem> <destino>".into()),
            },
            "mv" | "move" | "ren" => match args {
                [a, b] => {
                    let (de, para) = (self.caminho(a), self.destino(a, b));
                    if para.exists() {
                        Err(format!("mv: {} já existe (a RRS não sobrescreve)", para.display()))
                    } else {
                        std::fs::rename(&de, &para).map_err(|e| format!("mv: {e}"))
                    }
                }
                _ => Err("uso: mv <origem> <destino>".into()),
            },
            "rm" | "del" | "rmdir" | "rd" | "erase" => Err(
                "A RRS não apaga arquivos pelo terminal. Para descartar, use o Explorer (vai para a Lixeira): digite abrir .".into(),
            ),
            "clear" | "cls" => {
                self.limpar();
                Ok(())
            }
            "historico" | "history" => {
                let t: Vec<String> = self.historico.iter().enumerate().map(|(i, h)| format!("{:>4}  {h}", i + 1)).collect();
                self.saida(&t.join("\n"));
                Ok(())
            }
            "onde" | "which" | "where" => match args.first() {
                Some(a) => match encontrar_programa(a, &self.cwd) {
                    Ok(p) => {
                        let t = p.display().to_string();
                        self.saida(&t);
                        Ok(())
                    }
                    Err(e) => Err(e),
                },
                None => Err("uso: onde <programa>".into()),
            },
            "abrir" | "open" | "explorer" => {
                let alvo = self.caminho(args.first().map(String::as_str).unwrap_or("."));
                crate::terminal_studio::open_in_explorer(&alvo)
            }
            "ferramentas" => {
                let r = crate::ferramentas::raiz();
                let t = format!(
                    "Pasta: {}\nRust portátil: {}\nGit portátil: {}\ncargo usado aqui: {}\ngit usado aqui: {}",
                    r.display(),
                    sim_nao(crate::ferramentas::rust_instalado(&r)),
                    sim_nao(crate::ferramentas::git_instalado(&r)),
                    encontrar_programa("cargo", &self.cwd).map(|p| p.display().to_string()).unwrap_or_else(|e| e),
                    encontrar_programa("git", &self.cwd).map(|p| p.display().to_string()).unwrap_or_else(|e| e),
                );
                self.saida(&t);
                Ok(())
            }
            "exit" | "sair" => {
                self.info("Este terminal fica aberto enquanto a RRS estiver aberta. Use Limpar para recomeçar.");
                Ok(())
            }
            _ => return None,
        };
        Some(r)
    }

    fn caminho(&self, p: &str) -> PathBuf {
        let p = p.trim_matches('"');
        if p == "~" {
            return crate::terminal_studio::default_projects_dir();
        }
        let pb = Path::new(p);
        if pb.is_absolute() {
            pb.to_path_buf()
        } else {
            self.cwd.join(pb)
        }
    }

    /// `cp a.txt pasta/` vira `pasta/a.txt`.
    fn destino(&self, origem: &str, destino: &str) -> PathBuf {
        let d = self.caminho(destino);
        if d.is_dir() {
            if let Some(nome) = Path::new(origem).file_name() {
                return d.join(nome);
            }
        }
        d
    }

    fn cd(&mut self, alvo: Option<&str>) -> Result<(), String> {
        let novo = match alvo {
            None => crate::terminal_studio::default_projects_dir(),
            Some(a) => self.caminho(a),
        };
        let novo = novo.canonicalize().map_err(|_| format!("cd: a pasta {} não existe", novo.display()))?;
        if !novo.is_dir() {
            return Err(format!("cd: {} não é uma pasta", novo.display()));
        }
        self.cwd = sem_prefixo_unc(novo);
        Ok(())
    }

    fn ls(&mut self, alvo: Option<&str>) -> Result<(), String> {
        let pasta = alvo.map(|a| self.caminho(a)).unwrap_or_else(|| self.cwd.clone());
        let lista = std::fs::read_dir(&pasta).map_err(|e| format!("ls: {}: {e}", pasta.display()))?;
        let mut pastas = Vec::new();
        let mut arquivos = Vec::new();
        for e in lista.flatten() {
            let nome = e.file_name().to_string_lossy().to_string();
            match e.metadata() {
                Ok(m) if m.is_dir() => pastas.push(format!("{nome}/")),
                Ok(m) => arquivos.push(format!("{nome:<40} {}", tamanho_legivel(m.len()))),
                Err(_) => arquivos.push(nome),
            }
        }
        pastas.sort_by_key(|n| n.to_lowercase());
        arquivos.sort_by_key(|n| n.to_lowercase());
        if pastas.is_empty() && arquivos.is_empty() {
            self.info("(pasta vazia)");
        }
        for p in pastas {
            self.push(Tipo::Info, &p);
        }
        for a in arquivos {
            self.push(Tipo::Saida, &a);
        }
        Ok(())
    }

    fn cat(&mut self, a: &str) -> Result<(), String> {
        let p = self.caminho(a);
        let f = std::fs::File::open(&p).map_err(|e| format!("cat: {}: {e}", p.display()))?;
        let mut buf = Vec::new();
        f.take(MAX_CAT).read_to_end(&mut buf).map_err(|e| format!("cat: {e}"))?;
        if buf.iter().take(4096).any(|b| *b == 0) {
            return Err(format!("cat: {} parece binário", p.display()));
        }
        let t = String::from_utf8_lossy(&buf).to_string();
        self.saida(&t);
        if p.metadata().map(|m| m.len() > MAX_CAT).unwrap_or(false) {
            self.info("(mostrados só os primeiros 512 KB)");
        }
        Ok(())
    }

    fn cp(&mut self, a: &str, b: &str) -> Result<(), String> {
        let de = self.caminho(a);
        let para = self.destino(a, b);
        if !de.is_file() {
            return Err(format!("cp: {} não é um arquivo (pastas não são copiadas por aqui)", de.display()));
        }
        if para.exists() {
            return Err(format!("cp: {} já existe (a RRS não sobrescreve)", para.display()));
        }
        std::fs::copy(&de, &para).map(|_| ()).map_err(|e| format!("cp: {e}"))
    }

    fn iniciar(&mut self, prog: &str, args: &[String]) -> Result<(), String> {
        let caminho = encontrar_programa(prog, &self.cwd)?;
        let mut c = Command::new(&caminho);
        c.args(args)
            .current_dir(&self.cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // Sem cores ANSI nem barra de progresso que se redesenha: a saída vai para a tela da RRS.
            .env("CARGO_TERM_COLOR", "never")
            .env("CARGO_TERM_PROGRESS_WHEN", "never")
            .env("NO_COLOR", "1")
            .env("GIT_PAGER", "")
            .env("PAGER", "")
            .env("GIT_TERMINAL_PROMPT", "0");
        esconder_janela(&mut c);
        let mut child = c.spawn().map_err(|e| format!("não foi possível iniciar {}: {e}", caminho.display()))?;
        let (tx, rx) = mpsc::channel();
        for (pipe, tipo) in [
            (child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>), Tipo::Saida),
            (child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>), Tipo::Erro),
        ] {
            let tx = tx.clone();
            if let Some(p) = pipe {
                std::thread::spawn(move || ler_linhas(p, tipo, &tx));
            }
        }
        let nome = Path::new(prog).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| prog.to_string());
        self.rodando = Some(Rodando { stdin: child.stdin.take(), child, rx, inicio: Instant::now(), nome });
        Ok(())
    }

    /// Chamado a cada quadro: traz a saída nova e vê se o programa terminou.
    pub fn atualizar(&mut self) {
        let Some(r) = self.rodando.as_mut() else { return };
        let mut novas = Vec::new();
        while let Ok(l) = r.rx.try_recv() {
            novas.push(l);
        }
        let fim = r.child.try_wait().ok().flatten();
        for (tipo, t) in novas {
            self.push(tipo, &t);
        }
        let Some(status) = fim else { return };
        // Pega o que ainda estava no cano depois do fim.
        let r = self.rodando.take().expect("rodando");
        std::thread::sleep(std::time::Duration::from_millis(30));
        while let Ok((tipo, t)) = r.rx.try_recv() {
            self.push(tipo, &t);
        }
        let seg = r.inicio.elapsed().as_secs_f32();
        if status.success() {
            if seg >= 2.0 {
                self.info(&format!("✔ {} terminou em {seg:.1} s", r.nome));
            }
            self.proximo();
        } else {
            let codigo = status.code().map(|c| c.to_string()).unwrap_or_else(|| "?".into());
            self.erro(&format!("✖ {} terminou com código {codigo} ({seg:.1} s)", r.nome));
            self.fila.clear();
        }
    }

    /// Manda uma linha para a entrada do programa que está rodando (ex.: `cargo run` que pede um número).
    pub fn enviar_entrada(&mut self, texto: &str) {
        let Some(r) = self.rodando.as_mut() else { return };
        let ok = r.stdin.as_mut().map(|s| s.write_all(format!("{texto}\n").as_bytes()).and_then(|_| s.flush()).is_ok());
        let nome = r.nome.clone();
        if ok == Some(true) {
            self.push(Tipo::Comando, &format!("→ {texto}"));
        } else {
            self.erro(&format!("{nome} não está lendo entrada"));
        }
    }

    /// Fecha a entrada do programa (como Ctrl+Z/Ctrl+D): útil para quem lê até o fim.
    pub fn fechar_entrada(&mut self) {
        if let Some(r) = self.rodando.as_mut() {
            r.stdin = None;
        }
    }

    pub fn parar(&mut self) {
        self.fila.clear();
        if let Some(mut r) = self.rodando.take() {
            crate::subprocess::kill_tree(&mut r.child);
            let _ = r.child.wait();
            let nome = r.nome.clone();
            self.erro(&format!("⛔ {nome} parado"));
        }
    }

    /// Tab: completa o último pedaço com nomes de arquivos e pastas.
    pub fn completar(&self, entrada: &str) -> Option<String> {
        let inicio_ultimo = entrada.rfind(' ').map(|i| i + 1).unwrap_or(0);
        let (antes, ultimo) = entrada.split_at(inicio_ultimo);
        let ultimo_limpo = ultimo.trim_start_matches('"');
        let (pasta_txt, prefixo) = match ultimo_limpo.rfind(['/', '\\']) {
            Some(i) => (&ultimo_limpo[..=i], &ultimo_limpo[i + 1..]),
            None => ("", ultimo_limpo),
        };
        let pasta = if pasta_txt.is_empty() { self.cwd.clone() } else { self.caminho(pasta_txt) };
        let mut nomes: Vec<(String, bool)> = std::fs::read_dir(&pasta)
            .ok()?
            .flatten()
            .map(|e| (e.file_name().to_string_lossy().to_string(), e.path().is_dir()))
            .filter(|(n, _)| n.to_lowercase().starts_with(&prefixo.to_lowercase()))
            .collect();
        nomes.sort();
        let completo = match nomes.as_slice() {
            [] => return None,
            [(n, dir)] => format!("{n}{}", if *dir { "/" } else { "" }),
            varios => prefixo_comum(varios.iter().map(|(n, _)| n.as_str())),
        };
        if completo.len() <= prefixo.len() {
            return None;
        }
        let aspas = if completo.contains(' ') || ultimo.starts_with('"') { "\"" } else { "" };
        Some(format!("{antes}{aspas}{pasta_txt}{completo}"))
    }
}

/// Console antigo (aba Console & Terminal): roda a linha inteira e devolve o resultado, sem PowerShell.
pub fn rodar_ate_o_fim(
    cwd: &Path,
    linha: &str,
    cancel: &std::sync::atomic::AtomicBool,
) -> crate::terminal_studio::TerminalOutput {
    let inicio = Instant::now();
    let mut s = Shell::new(cwd.to_path_buf());
    s.linhas.clear();
    s.executar(linha);
    let limite = crate::subprocess::TERMINAL.timeout;
    let mut aviso = None;
    while s.rodando() {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            s.parar();
            aviso = Some("parado pelo botão Parar".to_string());
        } else if inicio.elapsed() >= limite {
            s.parar();
            aviso = Some("parado: passou do tempo máximo".to_string());
        } else {
            std::thread::sleep(std::time::Duration::from_millis(20));
            s.atualizar();
        }
    }
    let juntar = |t: &[Tipo]| -> String {
        s.linhas
            .iter()
            .filter(|l| t.contains(&l.tipo))
            .map(|l| l.texto.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    crate::terminal_studio::TerminalOutput {
        command: linha.trim().to_string(),
        stdout: juntar(&[Tipo::Saida, Tipo::Info]),
        stderr: juntar(&[Tipo::Erro]),
        success: !s.falhou,
        elapsed_ms: inicio.elapsed().as_millis() as u64,
        notice: aviso,
    }
}

const AJUDA: &str = "Comandos da própria RRS:
  cd <pasta>        entra na pasta (cd sozinho = pasta de projetos; cd .. = sobe)
  pwd               mostra a pasta atual
  ls / dir [pasta]  lista pastas e arquivos
  cat / type <arq>  mostra um arquivo de texto
  mkdir <pasta>     cria pasta        touch <arq>   cria arquivo vazio
  cp <de> <para>    copia arquivo     mv <de> <para> move/renomeia (não sobrescreve)
  echo <texto>      escreve o texto   clear / cls   limpa a tela
  historico         comandos já usados (setas ↑ ↓ no campo também)
  onde <programa>   mostra qual .exe será usado
  abrir [pasta]     abre a pasta no Explorer
  ferramentas       mostra o Rust e o Git portáteis em uso
Programas: cargo, rustc, rustup, git e qualquer .exe do PATH ou indicado por caminho.
  Encadeie com &&   ex.: cargo fmt && cargo clippy && cargo test
  Enquanto um programa roda, o campo manda texto para ele; Parar encerra.
Tab completa nomes de arquivos. A RRS não apaga arquivos por aqui.";

fn sim_nao(b: bool) -> &'static str {
    if b {
        "instalado"
    } else {
        "não instalado (aba Ferramentas)"
    }
}

fn tamanho_legivel(b: u64) -> String {
    match b {
        b if b >= 1 << 30 => format!("{:.1} GB", b as f64 / (1u64 << 30) as f64),
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / (1u64 << 20) as f64),
        b if b >= 1 << 10 => format!("{:.1} KB", b as f64 / 1024.0),
        b => format!("{b} B"),
    }
}

fn prefixo_comum<'a>(mut nomes: impl Iterator<Item = &'a str>) -> String {
    let Some(primeiro) = nomes.next() else { return String::new() };
    let mut p: Vec<char> = primeiro.chars().collect();
    for n in nomes {
        let m = p
            .iter()
            .zip(n.chars())
            .take_while(|(a, b)| a.to_lowercase().eq(b.to_lowercase()))
            .count();
        p.truncate(m);
    }
    p.into_iter().collect()
}

/// `canonicalize` no Windows devolve `\\?\C:\...`; para mostrar e para os programas, tira o prefixo.
fn sem_prefixo_unc(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(resto) if !resto.starts_with("UNC") => PathBuf::from(resto),
        _ => p,
    }
}

/// Divide em `&&` fora de aspas.
pub fn dividir_e(linha: &str) -> Vec<String> {
    let mut partes = Vec::new();
    let mut atual = String::new();
    let mut aspas: Option<char> = None;
    let mut it = linha.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' | '\'' if aspas.is_none() => {
                aspas = Some(c);
                atual.push(c);
            }
            c2 if Some(c2) == aspas => {
                aspas = None;
                atual.push(c);
            }
            '&' if aspas.is_none() && it.peek() == Some(&'&') => {
                it.next();
                partes.push(std::mem::take(&mut atual));
            }
            _ => atual.push(c),
        }
    }
    partes.push(atual);
    partes.into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}

/// Separa argumentos respeitando aspas duplas e simples.
pub fn tokens(cmd: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut aspas: Option<char> = None;
    let mut teve_aspas = false;
    for c in cmd.chars() {
        match aspas {
            Some(q) if c == q => aspas = None,
            Some(_) => atual.push(c),
            None if c == '"' || c == '\'' => {
                aspas = Some(c);
                teve_aspas = true;
            }
            None if c.is_whitespace() => {
                if !atual.is_empty() || teve_aspas {
                    v.push(std::mem::take(&mut atual));
                }
                teve_aspas = false;
            }
            None => atual.push(c),
        }
    }
    if !atual.is_empty() || teve_aspas {
        v.push(atual);
    }
    v
}

/// Acha o `.exe`: caminho dado (relativo à pasta atual) ou procura no PATH.
/// Recusa os shells do sistema e arquivos `.bat`/`.cmd` (que precisariam do cmd).
pub fn encontrar_programa(nome: &str, cwd: &Path) -> Result<PathBuf, String> {
    let base = Path::new(nome)
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if SHELLS_DO_SISTEMA.contains(&base.as_str()) {
        return Err(format!(
            "{nome}: este terminal é da própria RRS e não abre o terminal do computador. Os comandos básicos e os programas rodam aqui mesmo (digite ajuda)."
        ));
    }
    let ext = Path::new(nome).extension().map(|e| e.to_string_lossy().to_lowercase());
    if matches!(ext.as_deref(), Some("bat" | "cmd" | "ps1")) {
        return Err(format!("{nome}: scripts .bat/.cmd/.ps1 precisam do terminal do computador; aqui só rodam programas (.exe)"));
    }
    let com_exe = |p: PathBuf| -> Option<PathBuf> {
        if cfg!(windows) && ext.is_none() {
            let e = p.with_extension("exe");
            e.is_file().then_some(e)
        } else {
            p.is_file().then_some(p)
        }
    };
    if nome.contains(['/', '\\']) {
        let p = if Path::new(nome).is_absolute() { PathBuf::from(nome) } else { cwd.join(nome) };
        return com_exe(p).ok_or_else(|| format!("{nome}: programa não encontrado"));
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .find_map(|d| com_exe(d.join(nome)))
        .ok_or_else(|| format!("{nome}: comando não encontrado (digite ajuda; Rust e Git portáteis na aba Ferramentas)"))
}

fn ler_linhas(mut r: Box<dyn Read + Send>, tipo: Tipo, tx: &mpsc::Sender<(Tipo, String)>) {
    let mut buf = [0u8; 8192];
    let mut resto: Vec<u8> = Vec::new();
    loop {
        match r.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                resto.extend_from_slice(&buf[..n]);
                while let Some(i) = resto.iter().position(|b| *b == b'\n') {
                    let linha: Vec<u8> = resto.drain(..=i).collect();
                    let t = tirar_ansi(&String::from_utf8_lossy(&linha[..linha.len() - 1]));
                    if tx.send((tipo, t)).is_err() {
                        return;
                    }
                }
                // Pergunta sem quebra de linha ("Digite um número: "): mostra assim que chega.
                // Só quando parece pergunta, para não partir ao meio uma linha que chegou em pedaços.
                let pergunta = resto.ends_with(b": ") || resto.ends_with(b"? ") || resto.ends_with(b"> ");
                if pergunta && n < buf.len() {
                    let t = tirar_ansi(&String::from_utf8_lossy(&std::mem::take(&mut resto)));
                    let _ = tx.send((tipo, t));
                }
            }
        }
    }
    if !resto.is_empty() {
        let _ = tx.send((tipo, tirar_ansi(&String::from_utf8_lossy(&resto))));
    }
}

/// Remove códigos de cor/cursor do terminal (ESC [ ... letra).
pub fn tirar_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\u{1b}' {
            if it.peek() == Some(&'[') {
                it.next();
                for d in it.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else if c != '\r' {
            out.push(c);
        }
    }
    out
}

#[cfg(windows)]
fn esconder_janela(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NO_WINDOW);
}
#[cfg(not(windows))]
fn esconder_janela(_c: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn pasta_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("rrs-shell-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn texto(s: &Shell) -> String {
        // Só a saída: a linha do comando digitado repete o texto da própria linha.
        s.linhas
            .iter()
            .filter(|l| l.tipo != Tipo::Comando)
            .map(|l| l.texto.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn espera(s: &mut Shell) {
        let fim = Instant::now() + Duration::from_secs(60);
        while s.rodando() && Instant::now() < fim {
            s.atualizar();
            std::thread::sleep(Duration::from_millis(20));
        }
        s.atualizar();
    }

    #[test]
    fn separa_argumentos_e_e_comercial() {
        assert_eq!(tokens(r#"git commit -m "olá mundo" 'a b'"#), ["git", "commit", "-m", "olá mundo", "a b"]);
        assert_eq!(tokens(r#"echo """#), ["echo", ""]);
        assert_eq!(dividir_e("cargo fmt && cargo test"), ["cargo fmt", "cargo test"]);
        assert_eq!(dividir_e(r#"echo "a && b" && ls"#), [r#"echo "a && b""#, "ls"]);
        assert_eq!(tirar_ansi("\u{1b}[1;32mok\u{1b}[0m\r"), "ok");
    }

    #[test]
    fn comandos_proprios_sem_powershell() {
        let d = pasta_teste("emb");
        let mut s = Shell::new(d.clone());
        s.executar("mkdir sub && touch sub/a.txt && cp sub/a.txt sub/b.txt && mv sub/b.txt sub/c.txt && cd sub && ls");
        let t = texto(&s);
        assert!(t.contains("a.txt") && t.contains("c.txt") && !t.contains("b.txt"), "{t}");
        assert!(s.cwd.ends_with("sub"));
        s.executar("rm a.txt");
        assert!(s.cwd.join("a.txt").exists(), "rm não pode apagar");
        s.executar("cp a.txt c.txt");
        assert!(texto(&s).contains("não sobrescreve"));
        s.executar("cd pasta-que-nao-existe && echo nao-deve-aparecer");
        assert!(!texto(&s).contains("nao-deve-aparecer"));
        s.executar("cd ..");
        assert_eq!(s.cwd.file_name(), d.file_name());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn recusa_shell_do_sistema_e_scripts() {
        let d = std::env::temp_dir();
        for p in ["powershell", "cmd", "PowerShell.exe", "pwsh", "wt"] {
            assert!(encontrar_programa(p, &d).unwrap_err().contains("não abre o terminal"), "{p}");
        }
        assert!(encontrar_programa("build.bat", &d).unwrap_err().contains(".bat"));
        assert!(encontrar_programa("programa-que-nao-existe-rrs", &d).is_err());
    }

    #[test]
    fn completa_nomes_com_tab() {
        let d = pasta_teste("tab");
        std::fs::create_dir_all(d.join("projeto-um")).unwrap();
        std::fs::write(d.join("leia-me.txt"), b"x").unwrap();
        std::fs::write(d.join("leia-tambem.txt"), b"x").unwrap();
        let s = Shell::new(d.clone());
        assert_eq!(s.completar("cd proj").as_deref(), Some("cd projeto-um/"));
        assert_eq!(s.completar("cat le").as_deref(), Some("cat leia-"));
        assert_eq!(s.completar("cat zz"), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn roda_programa_direto_com_saida_ao_vivo() {
        let d = pasta_teste("prog");
        let mut s = Shell::new(d.clone());
        if encontrar_programa("cargo", &d).is_err() {
            return; // sem cargo no PATH dos testes
        }
        s.executar("cargo --version && echo depois-do-cargo");
        espera(&mut s);
        let t = texto(&s);
        assert!(t.contains("cargo 1."), "{t}");
        assert!(t.contains("depois-do-cargo"), "o && não continuou: {t}");
        s.executar("cargo comando-que-nao-existe && echo nao-deve-aparecer");
        espera(&mut s);
        let t = texto(&s);
        assert!(t.contains("terminou com código"), "{t}");
        assert!(!t.contains("nao-deve-aparecer"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Entrada para o programa rodando + "Fim da entrada": `sort` só responde depois do fim.
    #[cfg(windows)]
    #[test]
    fn manda_texto_para_o_programa_rodando() {
        let d = std::env::temp_dir();
        let mut s = Shell::new(d);
        s.executar("sort");
        assert!(s.rodando(), "sort não iniciou: {}", texto(&s));
        s.enviar_entrada("banana");
        s.enviar_entrada("abacaxi");
        s.fechar_entrada();
        espera(&mut s);
        let t = texto(&s);
        let a = t.find("abacaxi").expect("sem saída do sort");
        let b = t.rfind("banana").expect("sem saída do sort");
        assert!(a < b, "{t}");
        assert!(!s.falhou, "{t}");
    }

    #[test]
    fn guarda_no_maximo_as_ultimas_linhas() {
        let mut s = Shell::new(std::env::temp_dir());
        for i in 0..(MAX_LINHAS + 50) {
            s.push(Tipo::Saida, &i.to_string());
        }
        assert_eq!(s.linhas.len(), MAX_LINHAS);
        assert_eq!(s.linhas.back().unwrap().texto, (MAX_LINHAS + 49).to_string());
    }
}
