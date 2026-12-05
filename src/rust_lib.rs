//! Catálogo e Referência Completa da Biblioteca Rust (Standard Library `std` & Top Crates do Ecossistema).
//! Fornece documentação em português, assinatura de tipos essenciais, métodos principais, capítulos do Livro Oficial
//! e exemplos de código executáveis prontos para testar no editor da RRS e integrar a projetos Cargo.

/// Categoria de módulo ou biblioteca Rust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibCategory {
    Collections,
    SyncConcurrency,
    FsIo,
    Net,
    SystemOs,
    MemoryTypes,
    Ecosystem,
    GameDev,
    Database,
    Text,
    Traits,
    Security,
    Data,
    Gui,
}

impl LibCategory {
    /// Todas as categorias, na ordem do enum (usada pelos testes de tradução).
    #[cfg(test)]
    pub fn all() -> [LibCategory; 14] {
        use LibCategory::*;
        [Collections, SyncConcurrency, FsIo, Net, SystemOs, MemoryTypes, Ecosystem, GameDev, Database, Text, Traits, Security, Data, Gui]
    }

    pub fn label(self) -> &'static str {
        match self {
            LibCategory::Collections => "Coleções (std::collections)",
            LibCategory::SyncConcurrency => "Concorrência & Sincronização (std::sync, atomics)",
            LibCategory::FsIo => "Arquivos & Entrada/Saída (std::fs, std::io)",
            LibCategory::Net => "Redes & Web (std::net, axum, reqwest)",
            LibCategory::SystemOs => "Processos & Sistema (std::process, std::env, sysinfo)",
            LibCategory::MemoryTypes => "Tipos & Memória (std::cell, std::mem, Box)",
            LibCategory::Ecosystem => "Top Crates do Ecossistema (serde, tokio, clap, etc.)",
            LibCategory::GameDev => "Jogos & Gráficos (bevy, wgpu)",
            LibCategory::Database => "Bancos de Dados (sqlx, rusqlite)",
            LibCategory::Text => "Texto & Formatação (String, fmt, regex, Unicode)",
            LibCategory::Traits => "Traits, Genéricos & Erros (Option, Result, closures)",
            LibCategory::Security => "Segurança & Criptografia (hash, TLS, senhas)",
            LibCategory::Data => "Ciência de Dados & Matemática (polars, ndarray, nalgebra)",
            LibCategory::Gui => "Interfaces Gráficas & Terminal (egui, iced, ratatui)",
        }
    }
}

/// Representa um módulo da Standard Library ou Crate do ecossistema Rust.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustLibItem {
    pub id: &'static str,
    pub name: &'static str,
    pub category: LibCategory,
    pub summary: &'static str,
    pub description: &'static str,
    pub key_types: &'static [&'static str],
    pub key_methods: &'static [&'static str],
    pub example_code: &'static str,
    pub is_std: bool,
    pub cargo_dep: Option<&'static str>,
    pub docs_url: &'static str,
}

/// Capítulo do livro oficial "The Rust Programming Language" (O Livro de Rust).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustBookChapter {
    pub number: usize,
    pub title: &'static str,
    pub summary: &'static str,
    pub topics: &'static [&'static str],
    pub web_url_en: &'static str,
    pub web_url_pt: &'static str,
}

impl RustLibItem {
    fn en(&self, lang: crate::i18n::Lang) -> Option<&'static crate::conteudo_en::LibEn> {
        if lang == crate::i18n::Lang::En {
            crate::conteudo_en::lib(self.id)
        } else {
            None
        }
    }
    pub fn summary_in(&self, lang: crate::i18n::Lang) -> &'static str {
        self.en(lang).map_or(self.summary, |e| e.summary)
    }
    pub fn description_in(&self, lang: crate::i18n::Lang) -> &'static str {
        self.en(lang).map_or(self.description, |e| e.description)
    }
}

impl RustBookChapter {
    fn en(&self, lang: crate::i18n::Lang) -> Option<(&'static str, &'static str)> {
        if lang == crate::i18n::Lang::En {
            crate::conteudo_en::capitulo(self.number)
        } else {
            None
        }
    }
    pub fn title_in(&self, lang: crate::i18n::Lang) -> &'static str {
        self.en(lang).map_or(self.title, |e| e.0)
    }
    pub fn summary_in(&self, lang: crate::i18n::Lang) -> &'static str {
        self.en(lang).map_or(self.summary, |e| e.1)
    }
}

pub const RUST_BOOK_PDF_URL: &str = "https://doc.rust-lang.org/stable/book/print.html";
pub const RUST_BOOK_EN_URL: &str = "https://doc.rust-lang.org/book/";
pub const RUST_BOOK_PT_URL: &str = "https://rust-br.github.io/rust-book-pt-br/";

pub const RUST_BOOK_CHAPTERS: &[RustBookChapter] = &[
    RustBookChapter {
        number: 1,
        title: "Começando (Getting Started)",
        summary: "Instalação do rustup, primeiro Olá Mundo com rustc e introdução ao gerenciador de pacotes Cargo.",
        topics: &["rustup", "rustc", "cargo new", "cargo build", "cargo run"],
        web_url_en: "https://doc.rust-lang.org/book/ch01-00-getting-started.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch01-00-getting-started.html",
    },
    RustBookChapter {
        number: 2,
        title: "Programando um Jogo de Adivinhação",
        summary: "Primeiro projeto prático: let, mut, match, io::stdin(), tratamento de erros e crate rand.",
        topics: &["std::io", "mut", "rand", "cmp::Ordering", "loop", "match"],
        web_url_en: "https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch02-00-guessing-game-tutorial.html",
    },
    RustBookChapter {
        number: 3,
        title: "Conceitos Comuns de Programação",
        summary: "Variáveis, imutabilidade por padrão, tipos primitivos, funções e controle de fluxo.",
        topics: &["variables", "shadowing", "types", "functions", "if/else", "loops"],
        web_url_en: "https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch03-00-common-programming-concepts.html",
    },
    RustBookChapter {
        number: 4,
        title: "Entendendo Ownership (Posse)",
        summary: "O conceito central de Rust: ownership, regras da pilha e heap, referências, borrowing e slices.",
        topics: &["ownership rules", "move semantics", "&references", "&mut", "slices"],
        web_url_en: "https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch04-00-understanding-ownership.html",
    },
    RustBookChapter {
        number: 5,
        title: "Usando Structs para Dados Relacionados",
        summary: "Definindo e instanciando structs, structs clássicas, tuple structs e blocos de métodos impl.",
        topics: &["struct", "impl", "self", "associated functions", "derive(Debug)"],
        web_url_en: "https://doc.rust-lang.org/book/ch05-00-structs.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch05-00-structs.html",
    },
    RustBookChapter {
        number: 6,
        title: "Enums e Pattern Matching",
        summary: "Enums com dados acoplados, o operador match, Option<T> sem null e sintaxe if let.",
        topics: &["enum", "Option<T>", "match", "exhaustive patterns", "if let"],
        web_url_en: "https://doc.rust-lang.org/book/ch06-00-enums.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch06-00-enums.html",
    },
    RustBookChapter {
        number: 7,
        title: "Gerenciando Projetos Crescentes com Pacotes, Crates e Módulos",
        summary: "Sistema de módulos, caminhos absolutos e relativos, pub, use e separação em arquivos.",
        topics: &["packages", "crates", "mod", "pub", "use", "super"],
        web_url_en: "https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch07-00-modules.html",
    },
    RustBookChapter {
        number: 8,
        title: "Coleções Comuns (Vector, String, HashMap)",
        summary: "Estruturas dinâmicas na heap: Vec<T>, strings UTF-8 e HashMap<K, V>.",
        topics: &["Vec<T>", "String vs &str", "UTF-8", "HashMap", "entry api"],
        web_url_en: "https://doc.rust-lang.org/book/ch08-00-common-collections.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch08-00-common-collections.html",
    },
    RustBookChapter {
        number: 9,
        title: "Tratamento de Erros",
        summary: "Erros irrecuperáveis com panic! e erros recuperáveis com Result<T, E> e o operador ?.",
        topics: &["panic!", "Result<T, E>", "? operator", "unwrap / expect"],
        web_url_en: "https://doc.rust-lang.org/book/ch09-00-error-handling.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch09-00-error-handling.html",
    },
    RustBookChapter {
        number: 10,
        title: "Tipos Genéricos, Traits e Lifetimes",
        summary: "Abstração com tipos genéricos, polimorfismo via traits e garantia de validade com lifetimes ('a).",
        topics: &["generics <T>", "traits", "trait bounds", "lifetimes 'a"],
        web_url_en: "https://doc.rust-lang.org/book/ch10-00-generics.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch10-00-generics.html",
    },
    RustBookChapter {
        number: 11,
        title: "Escrevendo Testes Automatizados",
        summary: "Anatomia de testes unitários com #[test], assert!, assert_eq!, should_panic e testes de integração.",
        topics: &["#[test]", "assert_eq!", "cargo test", "integration tests"],
        web_url_en: "https://doc.rust-lang.org/book/ch11-00-testing.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch11-00-testing.html",
    },
    RustBookChapter {
        number: 12,
        title: "Projeto de E/S: Construindo o Minigrep",
        summary: "Projeto completo construindo uma ferramenta CLI como o grep: argumentos, leitura de arquivo e TDD.",
        topics: &["CLI arguments", "std::fs", "minigrep", "TDD", "refactoring"],
        web_url_en: "https://doc.rust-lang.org/book/ch12-00-an-io-project.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch12-00-an-io-project.html",
    },
    RustBookChapter {
        number: 13,
        title: "Recursos de Linguagens Funcionais: Iteradores e Closures",
        summary: "Closures capturando ambiente, a trait Iterator, adaptadores de iterador e custo zero de abstração.",
        topics: &["closures", "Fn/FnMut/FnOnce", "Iterator", "map/filter", "zero-cost"],
        web_url_en: "https://doc.rust-lang.org/book/ch13-00-functional-features.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch13-00-functional-features.html",
    },
    RustBookChapter {
        number: 14,
        title: "Mais sobre o Cargo e o Crates.io",
        summary: "Perfis de compilação release/dev, documentação com rustdoc, workspaces e publicação no crates.io.",
        topics: &["cargo profiles", "/// rustdoc", "cargo workspaces", "crates.io"],
        web_url_en: "https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch14-00-more-about-cargo.html",
    },
    RustBookChapter {
        number: 15,
        title: "Smart Pointers (Ponteiros Inteligentes)",
        summary: "Box<T> para heap, Rc<T> para contagem de referências, RefCell<T> para mutabilidade interior e drop.",
        topics: &["Box<T>", "Deref", "Drop", "Rc<T>", "RefCell<T>"],
        web_url_en: "https://doc.rust-lang.org/book/ch15-00-smart-pointers.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch15-00-smart-pointers.html",
    },
    RustBookChapter {
        number: 16,
        title: "Concorrência Sem Medo (Fearless Concurrency)",
        summary: "Threads com std::thread, passagem de mensagens por canais mpsc e estado compartilhado com Arc<Mutex<T>>.",
        topics: &["std::thread", "mpsc::channel", "Arc<T>", "Mutex<T>", "Send / Sync"],
        web_url_en: "https://doc.rust-lang.org/book/ch16-00-concurrency.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch16-00-concurrency.html",
    },
    RustBookChapter {
        number: 17,
        title: "Fundamentos de Programação Assíncrona: Async, Await, Futures e Streams",
        summary: "Futures, async/await, executar tarefas concorrentes, streams e como async se compara às threads.",
        topics: &["async fn", ".await", "Future", "Stream", "join!", "runtime"],
        web_url_en: "https://doc.rust-lang.org/book/ch17-00-async-await.html",
        web_url_pt: "https://doc.rust-lang.org/book/ch17-00-async-await.html",
    },
    RustBookChapter {
        number: 18,
        title: "Recursos de Orientação a Objetos em Rust",
        summary: "Encapsulamento, polimorfismo dinâmico com trait objects (dyn Trait) e implementação de State Pattern.",
        topics: &["OOP in Rust", "dyn Trait", "dispatch dynamic vs static", "state pattern"],
        web_url_en: "https://doc.rust-lang.org/book/ch18-00-oop.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch17-00-oop.html",
    },
    RustBookChapter {
        number: 19,
        title: "Padrões e Matching",
        summary: "Onde padrões podem ser usados (match, if let, while let, for), padrões refutáveis e guards.",
        topics: &["pattern syntax", "destructuring", "guards @", "refutable patterns"],
        web_url_en: "https://doc.rust-lang.org/book/ch19-00-patterns.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch18-00-patterns.html",
    },
    RustBookChapter {
        number: 20,
        title: "Recursos Avançados",
        summary: "Unsafe Rust, traits avançadas, tipos avançados, ponteiros brutos e macros declarativas/procedurais.",
        topics: &["unsafe", "raw pointers", "advanced traits", "macros", "procedural macros"],
        web_url_en: "https://doc.rust-lang.org/book/ch20-00-advanced-features.html",
        web_url_pt: "https://rust-br.github.io/rust-book-pt-br/ch19-00-more-lifetimes.html",
    },
    RustBookChapter {
        number: 21,
        title: "Projeto Final: Servidor Web Multithreaded",
        summary: "Projeto final: TCP listener, parsing de requisições HTTP e criação de um ThreadPool com canais.",
        topics: &["std::net::TcpListener", "HTTP parsing", "ThreadPool", "graceful shutdown"],
        web_url_en: "https://doc.rust-lang.org/book/ch21-00-final-project-a-web-server.html",
        web_url_pt: "https://doc.rust-lang.org/book/ch21-00-final-project-a-web-server.html",
    },
];

pub const RUST_LIBS: &[RustLibItem] = &[
// ─── COLEÇÕES ─────────────────────────────────────────────────────────────
    RustLibItem {
        id: "std_hashmap",
        name: "std::collections::HashMap",
        category: LibCategory::Collections,
        summary: "Tabela hash de chave-valor com complexidade média O(1) e proteção contra ataques HashDoS.",
        description: "\
O `HashMap<K, V>` armazena pares de chave e valor utilizando uma função de espalhamento (hasher criptograficamente seguro SipHash 1-3 por padrão).
É a estrutura de dados ideal para contadores, caches na memória, índices e mapeamentos rápidos.
As chaves precisam implementar as traits `Eq` e `Hash`.",
        key_types: &["HashMap<K, V>", "Entry<K, V>"],
        key_methods: &[
            ".insert(k, v) -> Option<V>",
            ".get(&k) -> Option<&V>",
            ".entry(k).or_insert(v)",
            ".remove(&k) -> Option<V>",
            ".contains_key(&k) -> bool",
        ],
        example_code: r#"use std::collections::HashMap;

fn main() {
    let mut inventario = HashMap::new();

    // Inserção simples
    inventario.insert("Espada de Rust", 3);
    inventario.insert("Poção de Vida", 10);
    inventario.insert("Escudo Élfico", 1);

    // Atualização com API de Entry (super idiomático em Rust)
    *inventario.entry("Poção de Vida").or_insert(0) += 5;

    println!("=== Inventário do Jogador ===");
    for (item, qtd) in &inventario {
        println!("  • {}: {} unidade(s)", item, qtd);
    }

    if let Some(qtd) = inventario.get("Poção de Vida") {
        println!("\nTotal de poções disponíveis: {}", qtd);
    }
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/collections/struct.HashMap.html",
    },
    RustLibItem {
        id: "std_btreemap",
        name: "std::collections::BTreeMap",
        category: LibCategory::Collections,
        summary: "Mapa ordenado baseado em B-Tree com busca, inserção e remoção em O(log n).",
        description: "\
Diferente do `HashMap`, o `BTreeMap<K, V>` mantém todas as chaves ordenadas de acordo com a trait `Ord`.
É ideal quando você precisa iterar pelas chaves em ordem crescente, fazer buscas por faixa de valores (`.range()`) ou quando prefere consumo de memória compacto e previsível sem dispersão de buckets.",
        key_types: &["BTreeMap<K, V>", "Range<K, V>"],
        key_methods: &[
            ".insert(k, v)",
            ".range(min..max)",
            ".first_key_value()",
            ".last_key_value()",
        ],
        example_code: r#"use std::collections::BTreeMap;

fn main() {
    let mut pontuacoes = BTreeMap::new();
    pontuacoes.insert("Carlos", 450);
    pontuacoes.insert("Alice", 920);
    pontuacoes.insert("Beatriz", 780);

    println!("=== Ranking Ordenado Alfabeticamente ===");
    for (nome, pontos) in &pontuacoes {
        println!("  {:<10} => {} pts", nome, pontos);
    }

    // Busca por intervalo de chaves
    println!("\nJogadores de A a B:");
    for (nome, pontos) in pontuacoes.range("A"..="B\u{ffff}") {
        println!("  • {}: {}", nome, pontos);
    }
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/collections/struct.BTreeMap.html",
    },
    RustLibItem {
        id: "std_vecdeque",
        name: "std::collections::VecDeque",
        category: LibCategory::Collections,
        summary: "Fila de duas pontas (Double-Ended Queue) baseada em buffer anular com inserção e remoção O(1) em ambas as extremidades.",
        description: "\
O `VecDeque<T>` é perfeito para implementar filas (FIFO), pilhas (LIFO), buffers circulares e filas de tarefas assíncronas.
Inserir ou remover itens no início (`.push_front()`, `.pop_front()`) ou no final (`.push_back()`, `.pop_back()`) custa apenas O(1) amortizado, ao contrário de um `Vec` tradicional que precisaria mover todos os elementos.",
        key_types: &["VecDeque<T>"],
        key_methods: &[
            ".push_back(val)",
            ".pop_front() -> Option<T>",
            ".push_front(val)",
            ".pop_back() -> Option<T>",
        ],
        example_code: r#"use std::collections::VecDeque;

fn main() {
    let mut fila_tarefas = VecDeque::new();

    // Enfileirando tarefas
    fila_tarefas.push_back("1. Verificar integridade SHA-256");
    fila_tarefas.push_back("2. Baixar instalador da release");
    fila_tarefas.push_back("3. Criar atalhos no Desktop");

    // Adiciona uma tarefa prioritária no início da fila
    fila_tarefas.push_front("0. [URGENTE] Conferir espaço em disco");

    println!("Processando fila FIFO:");
    while let Some(tarefa) = fila_tarefas.pop_front() {
        println!("  ▶ Executando: {}", tarefa);
    }
    println!("Todas as tarefas foram concluídas!");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/collections/struct.VecDeque.html",
    },
    RustLibItem {
        id: "std_binary_heap",
        name: "std::collections::BinaryHeap",
        category: LibCategory::Collections,
        summary: "Fila de prioridade (Priority Queue) baseada em Max-Heap com recuperação do maior elemento em O(1).",
        description: "\
O `BinaryHeap<T>` organiza seus elementos de forma que o maior item (de acordo com `Ord`) sempre fica no topo.
É amplamente utilizado no desenvolvimento de jogos (ordenação de eventos por tempo, algoritmo A* de pathfinding) e agendamento de tarefas prioritárias.",
        key_types: &["BinaryHeap<T>"],
        key_methods: &[
            ".push(val) -> O(log n)",
            ".pop() -> Option<T> -> O(log n)",
            ".peek() -> Option<&T> -> O(1)",
        ],
        example_code: r#"use std::collections::BinaryHeap;

#[derive(Eq, PartialEq)]
struct Tarefa {
    prioridade: u32,
    descricao: &'static str,
}

impl Ord for Tarefa {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.prioridade.cmp(&other.prioridade)
    }
}

impl PartialOrd for Tarefa {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut heap = BinaryHeap::new();
    heap.push(Tarefa { prioridade: 10, descricao: "Atualizar catálogo em segundo plano" });
    heap.push(Tarefa { prioridade: 99, descricao: "Responder clique do usuário na interface" });
    heap.push(Tarefa { prioridade: 50, descricao: "Verificar assinatura digital do executável" });

    println!("Executando tarefas por ordem de urgência (Max-Heap):");
    while let Some(t) = heap.pop() {
        println!("  [Prioridade {:>2}] {}", t.prioridade, t.descricao);
    }
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/collections/struct.BinaryHeap.html",
    },

    // ─── CONCORRÊNCIA E SINCRONIZAÇÃO ──────────────────────────────────────────
    RustLibItem {
        id: "std_sync_arc_mutex",
        name: "std::sync::{Arc, Mutex}",
        category: LibCategory::SyncConcurrency,
        summary: "Ponteiro atômico compartilhado (Arc) com trava de exclusão mútua segura (Mutex).",
        description: "\
A combinação `Arc<Mutex<T>>` é a forma canônica em Rust de compartilhar dados mutáveis entre múltiplas threads de forma segura sem risco de corrupção ou data races.
O `Arc` (Atomically Reference Counted) gerencia a contagem de referências atômicas na memória Heap.
O `Mutex` garante que apenas uma thread acesse os dados internos por vez. Em Rust, o Mutex guarda os dados dentro de si e destrava automaticamente ao sair de escopo (Drop)!",
        key_types: &["Arc<T>", "Mutex<T>", "MutexGuard<'a, T>"],
        key_methods: &[
            "Arc::clone(&arc)",
            "mutex.lock().unwrap()",
            "mutex.try_lock()",
        ],
        example_code: r#"use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Contador compartilhado entre 5 threads
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for id in 1..=5 {
        let contador_clone = Arc::clone(&contador);
        let h = thread::spawn(move || {
            for _ in 0..100 {
                let mut num = contador_clone.lock().unwrap();
                *num += 1;
            }
            println!("Thread #{} completou 100 incrementos.", id);
        });
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("\nValor final do contador: {}", *contador.lock().unwrap());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/sync/struct.Mutex.html",
    },
    RustLibItem {
        id: "std_sync_rwlock",
        name: "std::sync::RwLock",
        category: LibCategory::SyncConcurrency,
        summary: "Trava de leitura e escrita: múltiplas threads lendo simultaneamente ou exatamente uma gravando.",
        description: "\
O `RwLock<T>` (Reader-Writer Lock) maximiza a taxa de transferência em cenários onde leituras são muito mais frequentes que escritas (exemplo: catálogo de jogos em memória, lista de configurações).
Permite infinitos leitores concorrentes (`.read()`), mas exige acesso exclusivo para escrita (`.write()`).",
        key_types: &["RwLock<T>", "RwLockReadGuard", "RwLockWriteGuard"],
        key_methods: &[
            "lock.read().unwrap()",
            "lock.write().unwrap()",
        ],
        example_code: r#"use std::sync::RwLock;

fn main() {
    let config = RwLock::new(String::from("Modo Normal"));

    // Múltiplas leituras concorrentes
    {
        let r1 = config.read().unwrap();
        let r2 = config.read().unwrap();
        println!("Leitor 1 lê: {}", *r1);
        println!("Leitor 2 lê: {}", *r2);
    } // r1 e r2 saem de escopo e liberam a trava de leitura

    // Escrita exclusiva
    {
        let mut w = config.write().unwrap();
        *w = String::from("Modo Alto Desempenho RRS");
        println!("\nConfiguração atualizada com trava exclusiva!");
    }

    println!("Novo valor: {}", *config.read().unwrap());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/sync/struct.RwLock.html",
    },
    RustLibItem {
        id: "std_sync_mpsc",
        name: "std::sync::mpsc",
        category: LibCategory::SyncConcurrency,
        summary: "Canais de mensageria: Multi-Producer, Single-Consumer para envio de mensagens entre threads.",
        description: "\
Implementa o lema de concorrência de Rust: 'Não comunique compartilhando memória; compartilhe memória comunicando'.
Permite clonar múltiplos transmissores (`Sender`) que despacham dados de workers assíncronos para um único receptor central (`Receiver`).",
        key_types: &["Sender<T>", "Receiver<T>", "channel()"],
        key_methods: &[
            "tx.send(msg) -> Result<(), SendError<T>>",
            "rx.recv() -> Result<T, RecvError>",
            "rx.try_recv() -> Result<T, TryRecvError>",
        ],
        example_code: r#"use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    // Spawn de dois produtores paralelos
    for id in 1..=2 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            let msg = format!("Pacote de telemetria da Thread #{}", id);
            thread::sleep(Duration::from_millis(id * 50));
            tx_clone.send(msg).unwrap();
        });
    }
    drop(tx); // Fecha o canal original para que o loop rx termine

    // Consumidor central
    for recebido in rx {
        println!("✔ Recebido no canal: {}", recebido);
    }
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/sync/mpsc/index.html",
    },

    // ─── ARQUIVOS E ENTRADA/SAÍDA ──────────────────────────────────────────────
    RustLibItem {
        id: "std_fs",
        name: "std::fs",
        category: LibCategory::FsIo,
        summary: "Operações completas no sistema de arquivos: ler, gravar, criar diretórios, renomear e apagar.",
        description: "\
O módulo `std::fs` fornece a API nativa e segura para interagir com arquivos no disco.
Inclui atalhos convenientes como `fs::read_to_string` e `fs::write`, bem como a struct `File` com `OpenOptions` para controle granular de permissões, append e criação exclusiva.",
        key_types: &["File", "OpenOptions", "DirEntry", "Metadata"],
        key_methods: &[
            "fs::read_to_string(path) -> Result<String>",
            "fs::write(path, data) -> Result<()>",
            "fs::create_dir_all(path) -> Result<()>",
            "fs::read_dir(path) -> Result<ReadDir>",
        ],
        example_code: r#"use std::fs;

fn main() -> std::io::Result<()> {
    let demo_dir = std::env::temp_dir().join("rrs_lib_demo");
    fs::create_dir_all(&demo_dir)?;

    let arquivo = demo_dir.join("exemplo.txt");
    fs::write(&arquivo, "RRS - Riva Rust Store: Alto Desempenho e Segurança!")?;

    let texto = fs::read_to_string(&arquivo)?;
    println!("Conteúdo gravado e lido do arquivo:\n\"{}\"", texto);

    // Limpeza
    fs::remove_file(&arquivo)?;
    fs::remove_dir(&demo_dir)?;
    println!("\nArquivos de demonstração removidos com sucesso.");
    Ok(())
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/fs/index.html",
    },
    RustLibItem {
        id: "std_io",
        name: "std::io",
        category: LibCategory::FsIo,
        summary: "Abstrações fundamentais de I/O: traits Read e Write, buffers otimizados e streams do sistema.",
        description: "\
O módulo `std::io` define as traits centrais `Read`, `Write` e `Seek`.
`BufReader` e `BufWriter` adicionam buffers na memória RAM (geralmente de 8 KB), reduzindo centenas de chamadas lentas ao sistema operacional (syscalls) para uma única leitura/escrita em bloco.",
        key_types: &["BufReader<R>", "BufWriter<W>", "Read", "Write", "Seek"],
        key_methods: &[
            "reader.lines()",
            "reader.read_to_end(&mut buf)",
            "writer.write_all(bytes)",
            "writer.flush()",
        ],
        example_code: r#"use std::io::{self, BufRead, BufReader, Write};

fn main() -> io::Result<()> {
    let dados_em_memoria = b"Linha 1: Rust e moderna\nLinha 2: Sem vazamentos de memoria\nLinha 3: 100% nativa";
    let reader = BufReader::new(&dados_em_memoria[..]);

    println!("Lendo linhas com BufReader:");
    for (num, linha) in reader.lines().enumerate() {
        println!("  [{}] {}", num + 1, linha?);
    }

    let mut saida = Vec::new();
    saida.write_all(b"Saida gerada via trait Write.")?;
    println!("\nBytes gravados no buffer: {}", saida.len());
    Ok(())
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/io/index.html",
    },

    // ─── REDES E SOCKETS ───────────────────────────────────────────────────────
    RustLibItem {
        id: "std_net",
        name: "std::net",
        category: LibCategory::Net,
        summary: "Comunicação de rede TCP e UDP síncrona com controle total de conexões e endereçamento.",
        description: "\
Fornece conectividade nativa de baixo nível via sockets:
`TcpListener` para servidores que aceitam conexões de entrada;
`TcpStream` para clientes TCP confiáveis com troca de bytes;
`UdpSocket` para envio rápido de datagramas sem confirmação (muito usado em jogos e streaming).",
        key_types: &["TcpListener", "TcpStream", "UdpSocket", "SocketAddr", "IpAddr"],
        key_methods: &[
            "TcpListener::bind(addr)",
            "listener.accept()",
            "TcpStream::connect(addr)",
            "socket.send_to(buf, addr)",
        ],
        example_code: r#"use std::net::SocketAddr;

fn main() {
    let endereco: SocketAddr = "127.0.0.1:8080".parse().unwrap();
    println!("IP configurado: {}", endereco.ip());
    println!("Porta configurada: {}", endereco.port());
    println!("É loopback (local)? {}", endereco.ip().is_loopback());

    println!("\nPara abrir um servidor TCP real:");
    println!("  let listener = std::net::TcpListener::bind(\"127.0.0.1:8080\")?;");
    println!("  for stream in listener.incoming() {{ ... }}");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/net/index.html",
    },

    // ─── PROCESSOS E SISTEMA OPERACIONAL ───────────────────────────────────────
    RustLibItem {
        id: "std_process",
        name: "std::process::Command",
        category: LibCategory::SystemOs,
        summary: "Execução segura de programas e utilitários do sistema com controle de argumentos, pipes e saídas.",
        description: "\
O builder `Command` cria e gerencia subprocessos do sistema operacional.
Permite redirecionar entrada/saída (`Stdio::piped()`), configurar variáveis de ambiente e diretórios de execução, evitando as falhas clássicas de injeção de comando encontradas em linguagens com chamadas via shell.",
        key_types: &["Command", "Output", "Child", "Stdio", "ExitStatus"],
        key_methods: &[
            "Command::new(program)",
            ".arg(arg)",
            ".args(slice)",
            ".output() -> Result<Output>",
            ".status() -> Result<ExitStatus>",
            ".spawn() -> Result<Child>",
        ],
        example_code: r#"use std::process::Command;

fn main() {
    // Executa rustc --version diretamente sem passar por interpretador shell
    let output = Command::new("rustc")
        .arg("--version")
        .output();

    match output {
        Ok(out) => {
            let texto = String::from_utf8_lossy(&out.stdout);
            println!("Compilador Rust instalado no seu PC:\n{}", texto.trim());
        }
        Err(e) => {
            println!("Não foi possível chamar o rustc diretamente: {}", e);
        }
    }
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/process/struct.Command.html",
    },
    RustLibItem {
        id: "std_env",
        name: "std::env",
        category: LibCategory::SystemOs,
        summary: "Inspeção do ambiente de execução: variáveis de ambiente, argumentos CLI e diretório atual.",
        description: "\
Fornece funções para consultar argumentos passados na linha de comando (`env::args()`), ler e definir variáveis de ambiente (`env::var()`), consultar a pasta de arquivos temporários (`env::temp_dir()`) e o executável atual (`env::current_exe()`).",
        key_types: &["Args", "Vars", "VarError"],
        key_methods: &[
            "env::args() -> Args",
            "env::var(key) -> Result<String, VarError>",
            "env::current_dir() -> Result<PathBuf>",
            "env::temp_dir() -> PathBuf",
        ],
        example_code: r#"use std::env;

fn main() {
    println!("Diretório de trabalho atual: {:?}", env::current_dir().unwrap_or_default());
    println!("Pasta temporária do sistema: {:?}", env::temp_dir());

    if let Ok(user) = env::var("USERNAME") {
        println!("Usuário ativo no Windows: {}", user);
    }

    println!("\nArgumentos passados ao programa (total {}):", env::args().len());
    for (i, arg) in env::args().enumerate() {
        println!("  [{}] {}", i, arg);
    }
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/env/index.html",
    },

    // ─── MEMÓRIA, TIPOS E UTILITÁRIOS ──────────────────────────────────────────
    RustLibItem {
        id: "std_path",
        name: "std::path::{Path, PathBuf}",
        category: LibCategory::MemoryTypes,
        summary: "Manipulação agnóstica de caminhos de arquivos e pastas no Windows e Linux.",
        description: "\
`Path` (fatia emprestada) e `PathBuf` (caminho próprio alocado na Heap) representam caminhos de arquivos de forma segura, tratando automaticamente barras normais (`/`) e invertidas (`\\`), extensões, prefixos de drive e caminhos relativos/absolutos.",
        key_types: &["Path", "PathBuf", "Component"],
        key_methods: &[
            "path.join(other)",
            "path.parent()",
            "path.file_name()",
            "path.extension()",
            "path.is_file()",
            "path.is_dir()",
        ],
        example_code: r#"use std::path::PathBuf;

fn main() {
    let mut caminho = PathBuf::from("C:\\Jogos");
    caminho.push("Steam");
    caminho.push("steamapps");
    caminho.push("appmanifest_105600.acf");

    println!("Caminho completo: {}", caminho.display());
    println!("Nome do arquivo: {:?}", caminho.file_name());
    println!("Extensão: {:?}", caminho.extension());
    println!("Pasta pai: {:?}", caminho.parent());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/path/index.html",
    },
    RustLibItem {
        id: "std_time",
        name: "std::time::{Instant, Duration}",
        category: LibCategory::MemoryTypes,
        summary: "Medição de tempo monótono de alta precisão (benchmarks e profiling) e representação de intervalos.",
        description: "\
`Instant` mede o tempo transcorrido a partir de um relógio monótono garantido pelo processador que nunca volta no tempo (imune a ajustes de fuso horário ou sincronização NTP).
Ideal para benchmarks de velocidade, cálculo de taxas de quadros (FPS) e timeouts de rede.",
        key_types: &["Instant", "Duration", "SystemTime"],
        key_methods: &[
            "Instant::now()",
            "start.elapsed() -> Duration",
            "Duration::from_millis(ms)",
            "Duration::as_secs_f64()",
        ],
        example_code: r#"use std::time::{Duration, Instant};

fn main() {
    let inicio = Instant::now();

    // Simula uma computação matemática
    let mut soma: u64 = 0;
    for i in 1..=1_000_000 {
        soma = soma.wrapping_add(i);
    }

    let decorrido = inicio.elapsed();
    println!("Soma acumulada: {}", soma);
    println!("Tempo de execução: {:?} ({:.3} ms)", decorrido, decorrido.as_secs_f64() * 1000.0);
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/time/index.html",
    },

    // ─── TOP CRATES DO ECOSSISTEMA ─────────────────────────────────────────────
    RustLibItem {
        id: "crate_serde",
        name: "serde & serde_json",
        category: LibCategory::Ecosystem,
        summary: "O padrão da indústria para serialização e desserialização ultra veloz de dados com custo zero de abstração.",
        description: "\
`serde` permite transformar structs e enums de Rust em JSON, YAML, TOML, Bincode e MessagePack com simples anotações `#[derive(Serialize, Deserialize)]`.
Utiliza especialização do compilador para gerar código de parsing direto em linguagem de máquina sem uso de reflection em runtime.",
        key_types: &["Serialize", "Deserialize", "serde_json::Value"],
        key_methods: &[
            "serde_json::to_string(&data)",
            "serde_json::to_string_pretty(&data)",
            "serde_json::from_str::<T>(json_str)",
        ],
        example_code: r##"// Em projetos reais, adicione no Cargo.toml:
// serde = { version = "1.0", features = ["derive"] }
// serde_json = "1.0"

fn main() {
    let json_exemplo = r#"{
        "titulo": "Super Rust Bros",
        "estrelas": 5420,
        "plataformas": ["windows", "linux"]
    }"#;

    println!("JSON simulado recebido da API:\n{}", json_exemplo);
    println!("\nCom o serde, o código transforma isso direto em struct tipada com:");
    println!("  #[derive(serde::Deserialize)]");
    println!("  struct Jogo {{ titulo: String, estrelas: u32, plataformas: Vec<String> }}");
}
"##,
        is_std: false,
        cargo_dep: Some("serde = { version = \"1.0\", features = [\"derive\"] }\nserde_json = \"1.0\""),
        docs_url: "https://docs.rs/serde/latest/serde/",
    },
    RustLibItem {
        id: "crate_tokio",
        name: "tokio",
        category: LibCategory::Ecosystem,
        summary: "Runtime assíncrono para Rust com event loop multithreaded de altíssimo desempenho, timers e canais.",
        description: "\
O Tokio é o alicerce do ecossistema assíncrono em Rust.
Fornece o executor de tarefas assíncronas com work-stealing, I/O assíncrono não-bloqueante para sockets e arquivos, primitivas de sincronização (`tokio::sync::Mutex`) e timers assíncronos (`tokio::time::sleep`).",
        key_types: &["#[tokio::main]", "tokio::spawn", "tokio::sync::mpsc"],
        key_methods: &[
            "tokio::spawn(async move { ... })",
            "tokio::time::sleep(duration).await",
            "tokio::select! { ... }",
        ],
        example_code: r#"// Adicione no Cargo.toml:
// tokio = { version = "1.0", features = ["full"] }

fn main() {
    println!("Tokio é o motor assíncrono da RRS!");
    println!("Permite executar downloads simultâneos e consultas de rede em paralelo sem travar a interface.");
    println!("\nEstrutura típica de um app Tokio:");
    println!("  #[tokio::main]");
    println!("  async fn main() {{");
    println!("      let res = tokio::spawn(async {{ \"tarefa em background\" }}).await;");
    println!("  }}");
}
"#,
        is_std: false,
        cargo_dep: Some("tokio = { version = \"1\", features = [\"full\"] }"),
        docs_url: "https://docs.rs/tokio/latest/tokio/",
    },
    RustLibItem {
        id: "crate_reqwest",
        name: "reqwest",
        category: LibCategory::Ecosystem,
        summary: "Cliente HTTP e HTTPS ergonômico, seguro e moderno com suporte a JSON, streaming e TLS nativo.",
        description: "\
O `reqwest` simplifica requisições para APIs REST, downloads de arquivos e chamadas web com suporte a timeouts automáticos, pools de conexão reutilizáveis, cabeçalhos personalizados e proxies.",
        key_types: &["Client", "Response", "RequestBuilder"],
        key_methods: &[
            "Client::new()",
            "client.get(url).send().await",
            "response.json::<T>().await",
            "response.bytes().await",
        ],
        example_code: r#"// Adicione no Cargo.toml:
// reqwest = { version = "0.12", features = ["json"] }

fn main() {
    println!("O crate reqwest é usado pela RRS para:");
    println!("  • Consultar a API do GitHub Releases");
    println!("  • Baixar instaladores verificados com hash SHA-256");
    println!("  • Checar relatórios do VirusTotal");
    println!("\nExemplo de chamada assíncrona:");
    println!("  let body = reqwest::get(\"https://api.github.com\").await?.text().await?;");
}
"#,
        is_std: false,
        cargo_dep: Some("reqwest = { version = \"0.12\", features = [\"json\"] }"),
        docs_url: "https://docs.rs/reqwest/latest/reqwest/",
    },
    RustLibItem {
        id: "crate_anyhow",
        name: "anyhow & thiserror",
        category: LibCategory::Traits,
        summary: "Gerenciamento idiomático de erros: `anyhow` para aplicações e `thiserror` para bibliotecas.",
        description: "\
O `anyhow::Result<T>` permite retornar qualquer erro que implemente `std::error::Error` usando o operador `?`.
Permite adicionar contexto com `.with_context(|| \"mensagem explicativa\")`, facilitando o rastreio da causa raiz de falhas em disco, rede ou parsing.",
        key_types: &["anyhow::Result<T>", "anyhow::Context", "anyhow::bail!"],
        key_methods: &[
            "result.context(\"falha ao carregar\")",
            "anyhow::bail!(\"motivo do erro\")",
        ],
        example_code: r#"// Adicione no Cargo.toml:
// anyhow = "1.0"

use std::fs;

fn ler_config() -> Result<String, String> {
    // Simulação de tratamento seguro
    fs::read_to_string("config_inexistente.json")
        .map_err(|e| format!("Falha de I/O amigável: {}", e))
}

fn main() {
    match ler_config() {
        Ok(c) => println!("Config: {}", c),
        Err(e) => println!("Tratamento de erro capturado com sucesso: {}", e),
    }
}
"#,
        is_std: false,
        cargo_dep: Some("anyhow = \"1.0\""),
        docs_url: "https://docs.rs/anyhow/latest/anyhow/",
    },
    RustLibItem {
        id: "crate_clap",
        name: "clap",
        category: LibCategory::Ecosystem,
        summary: "Construtor de interfaces de linha de comando (CLI) profissionais com parsing automático de flags e help.",
        description: "\
O `clap` gera menus de ajuda com cores, subcomandos, validação de argumentos e autocompletar no terminal através de structs declarativas com `#[derive(Parser)]`.",
        key_types: &["Parser", "Subcommand", "Args"],
        key_methods: &[
            "Cli::parse()",
            "#[arg(short, long)]",
            "#[command(subcommand)]",
        ],
        example_code: r#"// Cargo.toml: clap = { version = "4", features = ["derive"] }
use clap::{Parser, Subcommand};

/// Gerenciador de tarefas de exemplo
#[derive(Parser, Debug)]
#[command(name = "tarefas", version, about)]
struct Cli {
    /// Mostra mais detalhes
    #[arg(short, long)]
    verboso: bool,

    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand, Debug)]
enum Comando {
    /// Adiciona uma tarefa
    Adicionar { titulo: String, #[arg(short, long, default_value_t = 1)] prioridade: u8 },
    /// Lista as tarefas
    Listar,
}

fn main() {
    // Ex.: tarefas adicionar "Estudar Rust" -p 3
    let cli = Cli::parse();
    match cli.comando {
        Comando::Adicionar { titulo, prioridade } => {
            println!("Adicionada: {titulo} (prioridade {prioridade})");
        }
        Comando::Listar => println!("(nenhuma tarefa ainda)"),
    }
    if cli.verboso {
        println!("modo detalhado ligado");
    }
}
"#,
        is_std: false,
        cargo_dep: Some("clap = { version = \"4\", features = [\"derive\"] }"),
        docs_url: "https://docs.rs/clap/latest/clap/",
    },
    RustLibItem {
        id: "crate_rayon",
        name: "rayon",
        category: LibCategory::Ecosystem,
        summary: "Paralelismo de dados para coleções e iteradores com divisão automática de carga em threads do processador.",
        description: "\
Com o `rayon`, basta trocar `.iter()` por `.par_iter()` para que qualquer laço sobre vetores passe a ser computado em paralelo em todos os núcleos físicos da sua CPU automaticamente com work-stealing!",
        key_types: &["ParallelIterator", "IntoParallelRefIterator"],
        key_methods: &[
            "vec.par_iter().map(...).collect()",
            "vec.par_sort()",
        ],
        example_code: r#"// Cargo.toml: rayon = "1"
use rayon::prelude::*;

fn eh_primo(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn main() {
    // Troque .iter() por .par_iter() e o trabalho é dividido entre os núcleos da CPU
    let numeros: Vec<u64> = (1..=2_000_000).collect();

    let qtd_primos = numeros.par_iter().filter(|n| eh_primo(**n)).count();
    println!("Primos até 2 milhões: {qtd_primos}");

    let soma_quadrados: u64 = numeros.par_iter().map(|n| n * n % 1_000_007).sum();
    println!("Soma dos quadrados (mod 1_000_007): {soma_quadrados}");

    let mut palavras = vec!["zebra", "abacaxi", "manga", "banana", "uva"];
    palavras.par_sort(); // ordenação paralela
    println!("{palavras:?}");

    // join: roda duas tarefas ao mesmo tempo
    let (a, b) = rayon::join(|| (1..=1000u64).sum::<u64>(), || (1..=20u64).product::<u64>());
    println!("soma = {a}, fatorial de 20 = {b}");
}
"#,
        is_std: false,
        cargo_dep: Some("rayon = \"1.10\""),
        docs_url: "https://docs.rs/rayon/latest/rayon/",
    },
    RustLibItem {
        id: "crate_rand",
        name: "rand",
        category: LibCategory::Ecosystem,
        summary: "Geração de números pseudo-aleatórios rápidos e criptograficamente seguros.",
        description: "\
O crate `rand` fornece geradores de aleatoriedade, sorteio de elementos em vetores (`.choose()`), embaralhamento (`.shuffle()`) e distribuições estatísticas.",
        key_types: &["Rng", "thread_rng", "random"],
        key_methods: &[
            "rng.gen_range(min..max)",
            "slice.choose(&mut rng)",
            "slice.shuffle(&mut rng)",
        ],
        example_code: r#"// Cargo.toml: rand = "0.8"
use rand::seq::SliceRandom;
use rand::Rng;

fn main() {
    let mut rng = rand::thread_rng();

    let dado: u8 = rng.gen_range(1..=6);
    let moeda = if rng.gen_bool(0.5) { "cara" } else { "coroa" };
    let temperatura: f64 = rng.gen_range(18.0..32.0);
    println!("Dado: {dado} | Moeda: {moeda} | Temperatura: {temperatura:.1} °C");

    // Embaralhar e sortear
    let mut baralho: Vec<String> = ["A", "2", "3", "J", "Q", "K"]
        .iter()
        .flat_map(|v| ["♠", "♥"].iter().map(move |n| format!("{v}{n}")))
        .collect();
    baralho.shuffle(&mut rng);
    println!("Mão: {:?}", &baralho[..3]);

    let premiado = ["Ana", "Bruno", "Carla", "Davi"].choose(&mut rng).unwrap();
    println!("Sorteado: {premiado}");

    // Senha aleatória com caracteres alfanuméricos
    let senha: String = rng
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(12)
        .map(char::from)
        .collect();
    println!("Senha: {senha}");
}
"#,
        is_std: false,
        cargo_dep: Some("rand = \"0.8\""),
        docs_url: "https://docs.rs/rand/latest/rand/",
    },

    // ─── COLEÇÕES ADICIONAIS ──────────────────────────────────────────────────
    RustLibItem {
        id: "std_hashset",
        name: "std::collections::HashSet",
        category: LibCategory::Collections,
        summary: "Conjunto de elementos únicos na memória com testes de pertinência O(1) e operações de união e interseção.",
        description: "\
O `HashSet<T>` implementa um conjunto matemático sem repetições baseado em tabela hash.
Ideal para deduplicação instantânea de dados, conferência de presença e testes rápidos de pertinência (`.contains()`).",
        key_types: &["HashSet<T>"],
        key_methods: &[
            ".insert(val) -> bool",
            ".contains(&val) -> bool",
            ".intersection(&other)",
            ".union(&other)",
            ".difference(&other)",
        ],
        example_code: r#"use std::collections::HashSet;

fn main() {
    let mut tags = HashSet::new();
    tags.insert("rust");
    tags.insert("segurança");
    tags.insert("concorrência");
    tags.insert("rust"); // duplicata ignorada

    println!("Total de tags únicas: {}", tags.len());
    println!("Contém 'rust'? {}", tags.contains("rust"));
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/collections/struct.HashSet.html",
    },
    RustLibItem {
        id: "std_btreeset",
        name: "std::collections::BTreeSet",
        category: LibCategory::Collections,
        summary: "Conjunto ordenado baseado em B-Tree com iteração crescente garantida e busca por intervalos.",
        description: "\
O `BTreeSet<T>` armazena elementos únicos mantendo-os sempre ordenados através de uma árvore B.
Permite consultas por intervalo (`.range()`) e recuperar o menor ou maior elemento com facilidade.",
        key_types: &["BTreeSet<T>"],
        key_methods: &[
            ".insert(val)",
            ".range(min..=max)",
            ".first() -> Option<&T>",
            ".last() -> Option<&T>",
        ],
        example_code: r#"use std::collections::BTreeSet;

fn main() {
    let mut notas = BTreeSet::new();
    notas.insert(85);
    notas.insert(92);
    notas.insert(70);
    notas.insert(100);

    println!("Notas ordenadas: {:?}", notas);
    println!("Maior nota: {:?}", notas.last());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/collections/struct.BTreeSet.html",
    },

    // ─── CONCORRÊNCIA E ATÔMICOS ───────────────────────────────────────────────
    RustLibItem {
        id: "std_atomic",
        name: "std::sync::atomic::{AtomicBool, AtomicUsize}",
        category: LibCategory::SyncConcurrency,
        summary: "Primitivas atômicas lock-free com instruções de hardware para contadores e flags seguras entre threads.",
        description: "\
Tipos atômicos fornecem sincronização livre de travas (lock-free) através de instruções diretas da CPU (como CMPXCHG).
Ideais para contadores globais de estatísticas, flags de encerramento (`AtomicBool`) e métricas sem o overhead de Mutex.",
        key_types: &["AtomicBool", "AtomicUsize", "Ordering"],
        key_methods: &[
            ".load(Ordering)",
            ".store(val, Ordering)",
            ".fetch_add(val, Ordering)",
            ".compare_exchange(..)",
        ],
        example_code: r#"use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let contador = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&contador);
        handles.push(thread::spawn(move || {
            c.fetch_add(10, Ordering::SeqCst);
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("Total atômico acumulado: {}", contador.load(Ordering::SeqCst));
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/sync/atomic/index.html",
    },
    RustLibItem {
        id: "std_once_lock",
        name: "std::sync::OnceLock",
        category: LibCategory::SyncConcurrency,
        summary: "Inicialização preguiçosa (lazy) segura e thread-safe de valores estáticos com custo zero após inicializado.",
        description: "\
`OnceLock<T>` (estabilizado em Rust 1.70+) é a solução nativa da linguagem para inicialização preguiçosa e variáveis globais seguras.
Garante que o valor seja computado exatamente uma única vez, mesmo sob concorrência intensa de múltiplas threads.",
        key_types: &["OnceLock<T>"],
        key_methods: &[
            ".get() -> Option<&T>",
            ".get_or_init(|| ...)",
            ".set(val) -> Result<()>",
        ],
        example_code: r#"use std::sync::OnceLock;

static CONFIG: OnceLock<String> = OnceLock::new();

fn get_config() -> &'static str {
    CONFIG.get_or_init(|| {
        println!("Inicializando configuração global (apenas 1x)...");
        "Modo Produção v1.0".to_string()
    })
}

fn main() {
    println!("Chamada 1: {}", get_config());
    println!("Chamada 2: {}", get_config());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/sync/struct.OnceLock.html",
    },

    // ─── MEMÓRIA E MUTABILIDADE INTERIOR ──────────────────────────────────────
    RustLibItem {
        id: "std_cell",
        name: "std::cell::{RefCell, Cell}",
        category: LibCategory::MemoryTypes,
        summary: "Mutabilidade interior em thread única: confere regras de empréstimo em tempo de execução ao invés de compilação.",
        description: "\
`RefCell<T>` permite mutar dados mesmo quando a referência externa é imutável (`&self`).
As regras de empréstimo de Rust (apenas 1 mutável ou N imutáveis) são conferidas em tempo de execução (`.borrow()` e `.borrow_mut()`).",
        key_types: &["RefCell<T>", "Cell<T>"],
        key_methods: &[
            ".borrow() -> Ref<T>",
            ".borrow_mut() -> RefMut<T>",
            ".get() (para Cell)",
            ".set(val) (para Cell)",
        ],
        example_code: r#"use std::cell::RefCell;

struct Logger {
    mensagens: RefCell<Vec<String>>,
}

impl Logger {
    fn registrar(&self, msg: &str) {
        // Muta o vetor interno mesmo com &self imutável
        self.mensagens.borrow_mut().push(msg.to_string());
    }
}

fn main() {
    let log = Logger { mensagens: RefCell::new(vec![]) };
    log.registrar("Iniciando app");
    log.registrar("Conexão OK");

    println!("Total de logs gravados: {}", log.mensagens.borrow().len());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/cell/index.html",
    },
    RustLibItem {
        id: "std_mem",
        name: "std::mem::{size_of, replace, take}",
        category: LibCategory::MemoryTypes,
        summary: "Manipulação avançada de layout de memória, tamanhos de structs e troca de valores sem cópia.",
        description: "\
O módulo `std::mem` oferece utilitários fundamentais para inspecionar memória em baixo nível (`size_of`, `align_of`)
e transferir posse de valores dentro de referências mutáveis (`replace`, `take`, `swap`) de forma 100% segura.",
        key_types: &["std::mem"],
        key_methods: &[
            "mem::size_of::<T>() -> usize",
            "mem::replace(&mut dest, src)",
            "mem::take(&mut dest)",
            "mem::drop(val)",
        ],
        example_code: r#"use std::mem;

struct Buffer {
    dados: Vec<u8>,
}

fn main() {
    let mut buf = Buffer { dados: vec![1, 2, 3, 4, 5] };
    
    // mem::take substitui o conteúdo por Vec::default() sem clonar
    let extraidos = mem::take(&mut buf.dados);

    println!("Dados extraídos: {:?}", extraidos);
    println!("Buffer original resetado: {:?}", buf.dados);
    println!("Tamanho de Buffer na stack: {} bytes", mem::size_of::<Buffer>());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/mem/index.html",
    },

    // ─── REDES E SERVIDORES ───────────────────────────────────────────────────
    RustLibItem {
        id: "std_net_tcplistener",
        name: "std::net::TcpListener",
        category: LibCategory::Net,
        summary: "Servidor de sockets TCP síncrono nativo para escuta de portas de rede e aceitação de conexões.",
        description: "\
`TcpListener` permite vincular uma porta local (como `127.0.0.1:8080`) e aceitar fluxos de clientes TCP (`TcpStream`).
É a base nativa sobre a qual servidores HTTP, proxies e protocolos de rede são construídos em Rust.",
        key_types: &["TcpListener", "Incoming"],
        key_methods: &[
            "TcpListener::bind(addr)",
            ".incoming() -> impl Iterator<Item = Result<TcpStream>>",
            ".accept() -> Result<(TcpStream, SocketAddr)>",
        ],
        example_code: r#"use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn atender(stream: TcpStream) -> std::io::Result<()> {
    let quem = stream.peer_addr()?;
    let mut leitor = BufReader::new(stream.try_clone()?);
    let mut saida = stream;
    let mut linha = String::new();
    while leitor.read_line(&mut linha)? > 0 {
        // Servidor de eco: devolve a linha em maiúsculas
        saida.write_all(linha.to_uppercase().as_bytes())?;
        linha.clear();
    }
    println!("{quem} desconectou");
    Ok(())
}

fn main() -> std::io::Result<()> {
    let servidor = TcpListener::bind("127.0.0.1:7878")?;
    println!("Escutando em 127.0.0.1:7878 (teste com um cliente TCP)");
    for conexao in servidor.incoming() {
        let stream = conexao?;
        // Uma thread por cliente
        thread::spawn(move || {
            if let Err(e) = atender(stream) {
                eprintln!("erro: {e}");
            }
        });
    }
    Ok(())
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/net/struct.TcpListener.html",
    },
    RustLibItem {
        id: "std_net_udp",
        name: "std::net::UdpSocket",
        category: LibCategory::Net,
        summary: "Comunicação rápida de datagramas UDP sem conexão para jogos multiplayer, DNS e streaming.",
        description: "\
O protocolo UDP é sem conexão e sem garantia de entrega, proporcionando latência ultrabaixa.
O `UdpSocket` nativo de Rust é perfeito para protocolos de jogos multiplayer, telemetria de IoT e resolução DNS.",
        key_types: &["UdpSocket"],
        key_methods: &[
            "UdpSocket::bind(addr)",
            ".send_to(&buf, dest)",
            ".recv_from(&mut buf)",
        ],
        example_code: r#"use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    // "Servidor" que responde pings
    let servidor = UdpSocket::bind("127.0.0.1:34254")?;
    thread::spawn(move || {
        let mut buf = [0u8; 512];
        for _ in 0..3 {
            let (n, origem) = servidor.recv_from(&mut buf).unwrap();
            let msg = String::from_utf8_lossy(&buf[..n]);
            let resposta = format!("pong: {msg}");
            servidor.send_to(resposta.as_bytes(), origem).unwrap();
        }
    });

    // Cliente
    let cliente = UdpSocket::bind("127.0.0.1:0")?; // porta livre qualquer
    cliente.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut buf = [0u8; 512];
    for i in 1..=3 {
        cliente.send_to(format!("ping {i}").as_bytes(), "127.0.0.1:34254")?;
        let (n, _) = cliente.recv_from(&mut buf)?;
        println!("{}", String::from_utf8_lossy(&buf[..n]));
    }
    Ok(())
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/net/struct.UdpSocket.html",
    },

    // ─── FRAMEWORKS WEB E BANCOS DE DADOS ────────────────────────────────────
    RustLibItem {
        id: "crate_axum",
        name: "axum",
        category: LibCategory::Net,
        summary: "Framework web moderno e ergonômico construído pela equipe do Tokio com extração tipada de requisições.",
        description: "\
Axum é o framework web preferido no ecossistema Rust atual.
Desenvolvido sobre Tokio e Tower, ele oferece roteamento rápido, middlewares modulares e extração declarativa de parâmetros via tipos (`Json<T>`, `Path<T>`, `Query<T>`).",
        key_types: &["Router", "Json", "Path", "response::IntoResponse"],
        key_methods: &[
            "Router::new().route(path, get(handler))",
            "serve(listener, router)",
        ],
        example_code: r#"// Cargo.toml: axum = "0.7", tokio = { version = "1", features = ["full"] },
//             serde = { version = "1", features = ["derive"] }
use axum::{extract::{Path, State}, routing::get, Json, Router};
use serde::Serialize;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct Estado {
    visitas: Arc<Mutex<u64>>,
}

#[derive(Serialize)]
struct Saudacao {
    mensagem: String,
    visita: u64,
}

async fn ola(Path(nome): Path<String>, State(estado): State<Estado>) -> Json<Saudacao> {
    let mut v = estado.visitas.lock().unwrap();
    *v += 1;
    Json(Saudacao { mensagem: format!("Olá, {nome}!"), visita: *v })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "API da RRS no ar" }))
        .route("/ola/:nome", get(ola))
        .with_state(Estado::default());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Abra http://127.0.0.1:3000/ola/Fabricio");
    axum::serve(listener, app).await.unwrap();
}
"#,
        is_std: false,
        cargo_dep: Some(r#"axum = "0.7"
tokio = { version = "1.0", features = ["full"] }"#),
        docs_url: "https://docs.rs/axum/latest/axum/",
    },
    RustLibItem {
        id: "crate_sqlx",
        name: "sqlx",
        category: LibCategory::Database,
        summary: "Driver SQL 100% Rust assíncrono com conferência de sintaxe e tipos das queries em tempo de compilação.",
        description: "\
SQLx permite escrever SQL puro com checagem em tempo de compilação sem necessidade de ORM pesado.
Garante em tempo de build que suas tabelas, colunas e tipos SQL batem exatamente com as structs de Rust através da macro `query_as!`. Suporta PostgreSQL, MySQL e SQLite.",
        key_types: &["PgPool", "SqlitePool", "query!", "query_as!"],
        key_methods: &[
            "SqlitePool::connect(&url).await",
            r#"query_as!(Struct, "SELECT id FROM tabela").fetch_all(&pool).await"#,
        ],
        example_code: r#"// Cargo.toml: sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite"] },
//             tokio = { version = "1", features = ["full"] }
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::Row;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite::memory:")
        .await?;

    sqlx::query("CREATE TABLE livros (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL, ano INTEGER)")
        .execute(&pool)
        .await?;

    for (titulo, ano) in [("O Livro de Rust", 2018), ("Rust in Action", 2021)] {
        sqlx::query("INSERT INTO livros (titulo, ano) VALUES (?, ?)")
            .bind(titulo)
            .bind(ano)
            .execute(&pool)
            .await?;
    }

    let linhas = sqlx::query("SELECT titulo, ano FROM livros WHERE ano > ?")
        .bind(2015)
        .fetch_all(&pool)
        .await?;
    for l in linhas {
        let titulo: String = l.get("titulo");
        let ano: i64 = l.get("ano");
        println!("{titulo} ({ano})");
    }
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"sqlx = { version = "0.8", features = ["runtime-tokio", "sqlite"] }"#),
        docs_url: "https://docs.rs/sqlx/latest/sqlx/",
    },
    RustLibItem {
        id: "crate_rusqlite",
        name: "rusqlite",
        category: LibCategory::Database,
        summary: "Bindings ergonômicos e seguros para SQLite embutido, padrão da indústria para aplicações desktop e locais.",
        description: "\
`rusqlite` é a biblioteca padrão para utilizar SQLite localmente em aplicações Rust (inclusive é a utilizada na própria RRS).
Garante transações ACID, preparação de statements cacheados e mapeamento flexível de colunas.",
        key_types: &["Connection", "Statement", "params!"],
        key_methods: &[
            "Connection::open(path)",
            ".execute(sql, params)",
            ".query_row(sql, params, |row| ..)",
        ],
        example_code: r#"// Cargo.toml: rusqlite = { version = "0.32", features = ["bundled"] }
use rusqlite::{params, Connection, Result};

#[derive(Debug)]
struct Contato {
    id: i64,
    nome: String,
    email: String,
}

fn main() -> Result<()> {
    let conn = Connection::open_in_memory()?; // ou Connection::open("agenda.db")
    conn.execute(
        "CREATE TABLE contato (id INTEGER PRIMARY KEY, nome TEXT NOT NULL, email TEXT NOT NULL)",
        [],
    )?;

    let tx = conn.unchecked_transaction()?;
    for (nome, email) in [("Ana", "ana@exemplo.com"), ("Bruno", "bruno@exemplo.com")] {
        tx.execute("INSERT INTO contato (nome, email) VALUES (?1, ?2)", params![nome, email])?;
    }
    tx.commit()?;

    let mut stmt = conn.prepare("SELECT id, nome, email FROM contato ORDER BY nome")?;
    let contatos = stmt.query_map([], |linha| {
        Ok(Contato { id: linha.get(0)?, nome: linha.get(1)?, email: linha.get(2)? })
    })?;
    for c in contatos {
        println!("{:?}", c?);
    }

    let total: i64 = conn.query_row("SELECT COUNT(*) FROM contato", [], |l| l.get(0))?;
    println!("Total: {total}");
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"rusqlite = "0.32""#),
        docs_url: "https://docs.rs/rusqlite/latest/rusqlite/",
    },

    // ─── DESENVOLVIMENTO DE JOGOS E GRÁFICOS ─────────────────────────────────
    RustLibItem {
        id: "crate_bevy",
        name: "bevy",
        category: LibCategory::GameDev,
        summary: "Game engine moderna e revolucionária em Rust baseada em Entity-Component-System (ECS) e renderização paralela.",
        description: "\
Bevy é a engine de jogos mais popular do ecossistema Rust.
Utiliza arquitetura puramente orientada a dados (ECS) com paralelização automática na CPU e pipeline moderno de renderização em 2D e 3D.",
        key_types: &["App", "Commands", "Query", "Res", "Component", "Resource"],
        key_methods: &[
            "App::new().add_plugins(DefaultPlugins).run()",
            "commands.spawn((ComponentA, ComponentB))",
        ],
        example_code: r#"// Cargo.toml: bevy = "0.14"
use bevy::prelude::*;

#[derive(Component)]
struct Girando {
    velocidade: f32,
}

fn configurar(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
    commands.spawn((
        SpriteBundle {
            sprite: Sprite { color: Color::srgb(0.9, 0.4, 0.1), custom_size: Some(Vec2::splat(120.0)), ..default() },
            ..default()
        },
        Girando { velocidade: 1.5 },
    ));
}

fn girar(tempo: Res<Time>, mut consulta: Query<(&Girando, &mut Transform)>) {
    for (g, mut t) in &mut consulta {
        t.rotate_z(g.velocidade * tempo.delta_seconds());
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, configurar)
        .add_systems(Update, girar)
        .run();
}
"#,
        is_std: false,
        cargo_dep: Some(r#"bevy = "0.14""#),
        docs_url: "https://docs.rs/bevy/latest/bevy/",
    },
    RustLibItem {
        id: "crate_wgpu",
        name: "wgpu",
        category: LibCategory::GameDev,
        summary: "API gráfica portável de altíssima performance para Vulkan, DirectX 12, Metal e WebGPU nativo.",
        description: "\
`wgpu` é a implementação em Rust da especificação WebGPU padrão da W3C.
Permite programar pipelines gráficos modernos de shaders e computação (GPGPU) compatíveis com Windows, Linux, macOS e Web sem alterar o código-fonte.",
        key_types: &["Device", "Queue", "RenderPipeline", "ShaderModule"],
        key_methods: &[
            "Instance::new(Backends::all())",
            "device.create_render_pipeline(&desc)",
            "queue.submit([command_buffer])",
        ],
        example_code: r#"// Cargo.toml: wgpu = "22", pollster = "0.3"
// Lista os adaptadores de vídeo e cria um dispositivo (base de qualquer app wgpu).
fn main() {
    pollster::block_on(async {
        let instancia = wgpu::Instance::default();

        for adaptador in instancia.enumerate_adapters(wgpu::Backends::all()) {
            let info = adaptador.get_info();
            println!("GPU: {} ({:?}, {:?})", info.name, info.device_type, info.backend);
        }

        let adaptador = instancia
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .expect("nenhuma GPU compatível");

        let (dispositivo, _fila) = adaptador
            .request_device(&wgpu::DeviceDescriptor::default(), None)
            .await
            .expect("falha ao criar o dispositivo");

        println!("Limite de textura 2D: {}", dispositivo.limits().max_texture_dimension_2d);
    });
}
"#,
        is_std: false,
        cargo_dep: Some(r#"wgpu = "22.0""#),
        docs_url: "https://docs.rs/wgpu/latest/wgpu/",
    },

    // ─── CRIPTOGRAFIA, REGEX E UTILITÁRIOS ────────────────────────────────────
    RustLibItem {
        id: "crate_regex",
        name: "regex",
        category: LibCategory::Text,
        summary: "Expressões regulares com tempo linear O(n) e garantia matemática contra ataques de ReDoS.",
        description: "\
O crate oficial `regex` compila expressões regulares em autômatos finitos (DFA/NFA).
Diferente de engines com backtracking (como PCRE ou Python), garante que o tempo de matching cresce estritamente proporcional ao tamanho do texto.",
        key_types: &["Regex", "Captures", "RegexBuilder"],
        key_methods: &[
            "Regex::new(pattern)",
            ".is_match(text) -> bool",
            ".captures(text) -> Option<Captures>",
            ".replace_all(text, rep)",
        ],
        example_code: r#"// Cargo.toml: regex = "1"
use regex::Regex;

fn main() {
    let texto = "Contato: ana@exemplo.com, bruno.silva@empresa.com.br. Tel: (41) 99876-5432";

    // Encontrar todos os e-mails
    let email = Regex::new(r"[\w.+-]+@[\w-]+(\.[\w-]+)+").unwrap();
    for m in email.find_iter(texto) {
        println!("e-mail: {}", m.as_str());
    }

    // Grupos com nome
    let tel = Regex::new(r"\((?P<ddd>\d{2})\)\s*(?P<num>\d{4,5}-\d{4})").unwrap();
    if let Some(c) = tel.captures(texto) {
        println!("DDD {} | número {}", &c["ddd"], &c["num"]);
    }

    // Validar e substituir
    let cep = Regex::new(r"^\d{5}-?\d{3}$").unwrap();
    for c in ["80010-000", "8001000", "abc"] {
        println!("{c:>10} é CEP? {}", cep.is_match(c));
    }
    let data = Regex::new(r"(\d{4})-(\d{2})-(\d{2})").unwrap();
    println!("{}", data.replace_all("Prova em 2026-12-01", "$3/$2/$1"));
}
"#,
        is_std: false,
        cargo_dep: Some(r#"regex = "1.10""#),
        docs_url: "https://docs.rs/regex/latest/regex/",
    },
    RustLibItem {
        id: "crate_sha2",
        name: "sha2",
        category: LibCategory::Security,
        summary: "Funções de hash criptográfico seguro da família SHA-2 (SHA-256 e SHA-512) com aceleração de hardware.",
        description: "\
O crate `sha2` implementa hashing criptográfico com suporte nativo a instruções de CPU (Intel SHA Extensions / ARMv8 Crypto).
É o padrão utilizado em conferência de integridade binária, autenticação de releases e blockchains.",
        key_types: &["Sha256", "Digest"],
        key_methods: &[
            "Sha256::new()",
            ".update(data)",
            ".finalize()",
        ],
        example_code: r#"// Cargo.toml: sha2 = "0.10", hex = "0.4"
use sha2::{Digest, Sha256, Sha512};
use std::io::Read;

fn sha256_de_arquivo(caminho: &std::path::Path) -> std::io::Result<String> {
    let mut arquivo = std::fs::File::open(caminho)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = arquivo.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]); // lê em pedaços: funciona com arquivos enormes
    }
    Ok(hex::encode(hasher.finalize()))
}

fn main() {
    let resumo = Sha256::digest(b"RRS - Riva Rust Store");
    println!("SHA-256: {}", hex::encode(resumo));

    let mut h = Sha512::new();
    h.update("parte 1 ");
    h.update("parte 2");
    println!("SHA-512: {}", hex::encode(h.finalize()));

    let exe = std::env::current_exe().unwrap();
    match sha256_de_arquivo(&exe) {
        Ok(hash) => println!("Hash deste programa: {hash}"),
        Err(e) => eprintln!("erro: {e}"),
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"sha2 = "0.10""#),
        docs_url: "https://docs.rs/sha2/latest/sha2/",
    },
    RustLibItem {
        id: "crate_indicatif",
        name: "indicatif",
        category: LibCategory::Gui,
        summary: "Barras de progresso e spinners animados para utilitários de linha de comando com estimativas de tempo.",
        description: "\
`indicatif` fornece barras de progresso visualmente elegantes no terminal com formatação de bytes (`12.5 MB / 100 MB`), ETA e contadores paralelos.",
        key_types: &["ProgressBar", "ProgressStyle", "MultiProgress"],
        key_methods: &[
            "ProgressBar::new(total)",
            ".set_style(style)",
            ".inc(delta)",
            ".finish_with_message(msg)",
        ],
        example_code: r#"// Cargo.toml: indicatif = "0.17"
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::thread;
use std::time::Duration;

fn main() {
    // Barra simples
    let barra = ProgressBar::new(100);
    barra.set_style(
        ProgressStyle::with_template("{spinner} [{bar:40.cyan/blue}] {pos}/{len} {msg} ({eta})")
            .unwrap()
            .progress_chars("=>-"),
    );
    for i in 0..100 {
        barra.set_message(format!("arquivo_{i}.rs"));
        barra.inc(1);
        thread::sleep(Duration::from_millis(20));
    }
    barra.finish_with_message("concluído");

    // Várias barras ao mesmo tempo (downloads paralelos)
    let multi = MultiProgress::new();
    let alcas: Vec<_> = (1..=3)
        .map(|n| {
            let pb = multi.add(ProgressBar::new(50 * n));
            thread::spawn(move || {
                for _ in 0..50 * n {
                    pb.inc(1);
                    thread::sleep(Duration::from_millis(10));
                }
                pb.finish();
            })
        })
        .collect();
    for a in alcas {
        a.join().unwrap();
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"indicatif = "0.17""#),
        docs_url: "https://docs.rs/indicatif/latest/indicatif/",
    },
    RustLibItem {
        id: "crate_colored",
        name: "colored",
        category: LibCategory::Gui,
        summary: "Colorização e estilização de texto no terminal com sintaxe fluente e suporte a Windows 10/11 ANSI.",
        description: "\
Permite adicionar cores, negrito, sublinhado e fundos ao terminal com simples chamadas como `'Texto'.green().bold()`.",
        key_types: &["Colorize"],
        key_methods: &[
            ".red()",
            ".green()",
            ".blue()",
            ".bold()",
            ".italic()",
        ],
        example_code: r#"// Cargo.toml: colored = "2"
use colored::Colorize;

fn registrar(nivel: &str, msg: &str) {
    let etiqueta = match nivel {
        "erro" => "ERRO".red().bold(),
        "aviso" => "AVISO".yellow().bold(),
        "ok" => " OK ".black().on_green(),
        _ => "INFO".blue(),
    };
    println!("[{etiqueta}] {msg}");
}

fn main() {
    println!("{}", "Relatório de build".bold().underline());
    registrar("info", "compilando 42 crates");
    registrar("aviso", "variável `x` não usada");
    registrar("erro", "faltou `;` na linha 10");
    registrar("ok", "testes passaram");

    let progresso = 0.75;
    let cheio = (progresso * 20.0) as usize;
    println!("{}{} {:.0}%", "█".repeat(cheio).green(), "░".repeat(20 - cheio).dimmed(), progresso * 100.0);
    println!("{}", "texto em tom RGB laranja".truecolor(220, 105, 30));
}
"#,
        is_std: false,
        cargo_dep: Some(r#"colored = "2.1""#),
        docs_url: "https://docs.rs/colored/latest/colored/",
    },
    RustLibItem {
        id: "crate_tempfile",
        name: "tempfile",
        category: LibCategory::FsIo,
        summary: "Criação e limpeza automática de arquivos e pastas temporárias protegidas contra colisões de nome.",
        description: "\
`tempfile` gerencia arquivos na pasta `%TEMP%` do sistema que são automaticamente excluídos quando saem de escopo (RAII via trait `Drop`).",
        key_types: &["NamedTempFile", "TempDir"],
        key_methods: &[
            "NamedTempFile::new()",
            "TempDir::new()",
            ".path()",
        ],
        example_code: r#"// Cargo.toml: tempfile = "3"
use std::io::{Read, Seek, SeekFrom, Write};
use tempfile::{tempdir, NamedTempFile};

fn main() -> std::io::Result<()> {
    // Arquivo temporário anônimo: some sozinho quando sai de escopo
    let mut arq = tempfile::tempfile()?;
    writeln!(arq, "dados de teste")?;
    arq.seek(SeekFrom::Start(0))?;
    let mut lido = String::new();
    arq.read_to_string(&mut lido)?;
    println!("lido: {}", lido.trim());

    // Arquivo com nome (útil para passar o caminho a outra função)
    let mut nomeado = NamedTempFile::new()?;
    write!(nomeado, "configuração = 1")?;
    println!("caminho: {}", nomeado.path().display());

    // Pasta temporária inteira (ótimo em testes)
    let pasta = tempdir()?;
    let caminho = pasta.path().join("relatorio.txt");
    std::fs::write(&caminho, "ok")?;
    println!("existe? {}", caminho.exists());
    pasta.close()?; // apaga a pasta e tudo dentro
    println!("depois de fechar: {}", caminho.exists());
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"tempfile = "3.10""#),
        docs_url: "https://docs.rs/tempfile/latest/tempfile/",
    },
    RustLibItem {
        id: "crate_toml",
        name: "toml",
        category: LibCategory::Ecosystem,
        summary: "Parser e serializador para o formato TOML, o padrão oficial de arquivos de configuração em Rust.",
        description: "\
Utilizado pelo próprio Cargo para o `Cargo.toml`. Permite carregar e salvar configurações humanas e legíveis com validação via `serde`.",
        key_types: &["toml::Value", "toml::from_str", "toml::to_string"],
        key_methods: &[
            "toml::from_str::<T>(content)",
            "toml::to_string_pretty(&val)",
        ],
        example_code: r##"// Cargo.toml: toml = "0.8", serde = { version = "1", features = ["derive"] }
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    titulo: String,
    servidor: Servidor,
    #[serde(default)]
    usuarios: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Servidor {
    porta: u16,
    debug: bool,
}

fn main() {
    let texto = r#"
titulo = "Minha API"
usuarios = ["ana", "bruno"]

[servidor]
porta = 8080
debug = true
"#;
    let mut cfg: Config = toml::from_str(texto).expect("TOML inválido");
    println!("{cfg:#?}");

    cfg.servidor.porta = 9090;
    cfg.usuarios.push("carla".into());
    let novo = toml::to_string_pretty(&cfg).unwrap();
    println!("--- salvo ---\n{novo}");
}
"##,
        is_std: false,
        cargo_dep: Some(r#"toml = "0.8""#),
        docs_url: "https://docs.rs/toml/latest/toml/",
    },
    RustLibItem {
        id: "crate_bincode",
        name: "bincode",
        category: LibCategory::Ecosystem,
        summary: "Codificador e decodificador binário ultrarrápido e compacto para comunicação entre processos ou arquivos de save.",
        description: "\
Diferente de JSON ou XML, `bincode` grava structs na forma binária direta da memória.
Gera arquivos mínimos sem overhead de texto, com velocidades de serialização na ordem de gigabytes por segundo.",
        key_types: &["bincode::serialize", "bincode::deserialize"],
        key_methods: &[
            "bincode::serialize(&data)",
            "bincode::deserialize::<T>(&bytes)",
        ],
        example_code: r#"// Cargo.toml: bincode = "1.3", serde = { version = "1", features = ["derive"] }
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct SaveDoJogo {
    jogador: String,
    nivel: u32,
    posicao: (f32, f32),
    inventario: Vec<(String, u16)>,
}

fn main() {
    let save = SaveDoJogo {
        jogador: "Fabricio".into(),
        nivel: 12,
        posicao: (104.5, -33.0),
        inventario: vec![("poção".into(), 5), ("espada".into(), 1)],
    };

    // Formato binário compacto e muito rápido
    let bytes = bincode::serialize(&save).unwrap();
    println!("{} bytes em binário", bytes.len());

    std::fs::write(std::env::temp_dir().join("save.bin"), &bytes).unwrap();

    let lido: SaveDoJogo = bincode::deserialize(&bytes).unwrap();
    assert_eq!(lido, save);
    println!("Carregado: {lido:?}");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"bincode = "1.3""#),
        docs_url: "https://docs.rs/bincode/latest/bincode/",
    },
    RustLibItem {
        id: "crate_sysinfo",
        name: "sysinfo",
        category: LibCategory::SystemOs,
        summary: "Monitoramento de hardware multiplataforma: uso de CPU por núcleo, memória RAM/Swap, discos e processos.",
        description: "\
`sysinfo` permite inspecionar recursos do computador em tempo real.
Ideal para diagnósticos de sistema, painéis de monitoramento e ferramentas de otimização de máquina.",
        key_types: &["System", "Disks", "Networks", "Pid"],
        key_methods: &[
            "System::new_all()",
            ".refresh_all()",
            ".total_memory()",
            ".used_memory()",
            ".cpus()",
        ],
        example_code: r#"// Cargo.toml: sysinfo = "0.32"
use sysinfo::{Disks, System};

fn main() {
    let mut sys = System::new_all();
    sys.refresh_all();

    println!("Sistema: {} {}", System::name().unwrap_or_default(), System::os_version().unwrap_or_default());
    println!("CPU: {} núcleos", sys.cpus().len());
    println!(
        "Memória: {} MB usados de {} MB",
        sys.used_memory() / 1024 / 1024,
        sys.total_memory() / 1024 / 1024
    );

    for disco in Disks::new_with_refreshed_list().list() {
        let livre = disco.available_space() as f64 / 1e9;
        let total = disco.total_space() as f64 / 1e9;
        println!("Disco {:?}: {livre:.1} GB livres de {total:.1} GB", disco.mount_point());
    }

    // Os 5 processos que mais usam memória
    let mut processos: Vec<_> = sys.processes().values().collect();
    processos.sort_by_key(|p| std::cmp::Reverse(p.memory()));
    for p in processos.iter().take(5) {
        println!("{:>8} MB  {:?}", p.memory() / 1024 / 1024, p.name());
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"sysinfo = "0.30""#),
        docs_url: "https://docs.rs/sysinfo/latest/sysinfo/",
    },
    RustLibItem {
        id: "crate_parking_lot",
        name: "parking_lot",
        category: LibCategory::SyncConcurrency,
        summary: "Implementações compactas e significativamente mais rápidas de Mutex, RwLock e Condvar que a Standard Library.",
        description: "\
`parking_lot` substitui primitivas de sincronização da std por versões que ocupam apenas 1 byte por lock, não sofrem de envenenamento e oferecem timeouts e locks reentrantes.",
        key_types: &["Mutex", "RwLock", "Condvar", "ReentrantMutex"],
        key_methods: &[
            "Mutex::new(val)",
            ".lock()",
            "RwLock::new(val)",
            ".read()",
            ".write()",
        ],
        example_code: r#"// Cargo.toml: parking_lot = "0.12"
use parking_lot::{Mutex, RwLock};
use std::sync::Arc;
use std::thread;

fn main() {
    // Mutex do parking_lot: lock() não devolve Result (não há "envenenamento")
    let contador = Arc::new(Mutex::new(0u64));
    let alcas: Vec<_> = (0..8)
        .map(|_| {
            let c = Arc::clone(&contador);
            thread::spawn(move || {
                for _ in 0..10_000 {
                    *c.lock() += 1;
                }
            })
        })
        .collect();
    for a in alcas {
        a.join().unwrap();
    }
    println!("contador = {}", contador.lock());

    // RwLock: muitos leitores ao mesmo tempo, um escritor por vez
    let config = Arc::new(RwLock::new(String::from("tema=escuro")));
    {
        let leitura1 = config.read();
        let leitura2 = config.read();
        println!("{leitura1} / {leitura2}");
    }
    *config.write() = "tema=claro".into();
    println!("agora: {}", config.read());

    // try_lock não espera: útil para evitar travar a interface
    if let Some(mut g) = contador.try_lock() {
        *g = 0;
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"parking_lot = "0.12""#),
        docs_url: "https://docs.rs/parking_lot/latest/parking_lot/",
    },
    RustLibItem {
        id: "crate_tower",
        name: "tower",
        category: LibCategory::Net,
        summary: "Abstração modular de serviços cliente/servidor com middlewares de timeout, rate limit e retentativas.",
        description: "\
`tower` padroniza componentes reutilizáveis para redes e clientes HTTP/gRPC.
Permite encadear middlewares de autenticação, limitação de taxa, tracing e fallback de forma totalmente combinável.",
        key_types: &["Service", "ServiceBuilder", "Layer", "Timeout"],
        key_methods: &[
            "ServiceBuilder::new()",
            ".timeout(Duration)",
            ".rate_limit(100, Duration)",
        ],
        example_code: r#"// Cargo.toml: tower = { version = "0.5", features = ["util"] }, tokio = { version = "1", features = ["full"] }
use std::time::Duration;
use tower::{service_fn, Service, ServiceBuilder, ServiceExt};

// Um "serviço" é qualquer coisa que recebe um pedido e devolve uma resposta assíncrona
async fn dobrar(n: u32) -> Result<u32, std::convert::Infallible> {
    Ok(n * 2)
}

#[tokio::main]
async fn main() {
    // Camadas (middlewares) empilhadas em volta do serviço
    let mut servico = ServiceBuilder::new()
        .concurrency_limit(10) // no máximo 10 pedidos ao mesmo tempo
        .timeout(Duration::from_secs(1)) // desiste depois de 1 s
        .service(service_fn(dobrar));

    for n in [1, 21, 50] {
        let resposta = servico.ready().await.unwrap().call(n).await.unwrap();
        println!("{n} → {resposta}");
    }

    // map_response transforma a saída sem mexer no serviço original
    let texto = service_fn(dobrar).map_response(|v| format!("resultado: {v}"));
    println!("{}", texto.oneshot(7).await.unwrap());
}
"#,
        is_std: false,
        cargo_dep: Some(r#"tower = "0.5""#),
        docs_url: "https://docs.rs/tower/latest/tower/",
    },
    RustLibItem {
        id: "crate_flume",
        name: "flume",
        category: LibCategory::SyncConcurrency,
        summary: "Canais MPMC (multi-produtor multi-consumidor) ultrarrápidos com suporte simultâneo a código síncrono e assíncrono.",
        description: "\
`flume` é um canal seguro e extremamente performático que conecta tarefas síncronas e assíncronas (Tokio/async-std) sem overhead.",
        key_types: &["Sender", "Receiver", "bounded", "unbounded"],
        key_methods: &[
            "flume::unbounded()",
            "flume::bounded(cap)",
            ".send(val)",
            ".recv()",
        ],
        example_code: r#"// Cargo.toml: flume = "0.11"
use std::thread;
use std::time::Duration;

fn main() {
    // Canal com limite: quem envia espera quando a fila enche (controle de fluxo)
    let (tx, rx) = flume::bounded::<String>(4);

    // Vários produtores
    for id in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            for n in 0..3 {
                tx.send(format!("produtor {id} → item {n}")).unwrap();
                thread::sleep(Duration::from_millis(30));
            }
        });
    }
    drop(tx);

    // Vários consumidores (o Receiver do flume também pode ser clonado)
    let rx2 = rx.clone();
    let c2 = thread::spawn(move || rx2.iter().count());
    let mut recebidos = 0;
    while let Ok(msg) = rx.recv_timeout(Duration::from_millis(500)) {
        println!("{msg}");
        recebidos += 1;
    }
    let outros = c2.join().unwrap();
    println!("consumidor 1: {recebidos}, consumidor 2: {outros}");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"flume = "0.11""#),
        docs_url: "https://docs.rs/flume/latest/flume/",
    },
    RustLibItem {
        id: "crate_dialoguer",
        name: "dialoguer",
        category: LibCategory::Gui,
        summary: "Prompts interativos no terminal: perguntas, seleções de menu com setas, confirmações e senhas.",
        description: "\
`dialoguer` torna CLIs interativas e amigáveis ao usuário como instaladores profissionais.
Permite selecionar opções de listas interativas, solicitar confirmações [s/N] e digitar senhas ocultando os caracteres.",
        key_types: &["Input", "Select", "MultiSelect", "Confirm", "Password"],
        key_methods: &[
            "Input::new().interact()",
            "Select::new().items(&items).interact()",
            "Confirm::new().interact()",
        ],
        example_code: r#"// Cargo.toml: dialoguer = "0.11"
use dialoguer::{theme::ColorfulTheme, Confirm, Input, MultiSelect, Password, Select};

fn main() {
    let tema = ColorfulTheme::default();

    let nome: String = Input::with_theme(&tema).with_prompt("Seu nome").default("Fabricio".into()).interact_text().unwrap();

    let linguagens = ["Rust", "Python", "TypeScript", "C++"];
    let escolha = Select::with_theme(&tema).with_prompt("Linguagem favorita").items(&linguagens).default(0).interact().unwrap();

    let extras = MultiSelect::with_theme(&tema)
        .with_prompt("O que instalar? (espaço marca)")
        .items(&["clippy", "rustfmt", "rust-analyzer"])
        .interact()
        .unwrap();

    let _senha = Password::with_theme(&tema).with_prompt("Senha").with_confirmation("Repita", "Não confere").interact().unwrap();

    if Confirm::with_theme(&tema).with_prompt("Salvar?").default(true).interact().unwrap() {
        println!("{nome} gosta de {} e quer {} extras", linguagens[escolha], extras.len());
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"dialoguer = "0.11""#),
        docs_url: "https://docs.rs/dialoguer/latest/dialoguer/",
    },
    RustLibItem {
        id: "crate_dotenvy",
        name: "dotenvy",
        category: LibCategory::SystemOs,
        summary: "Carregamento seguro e ergonômico de variáveis de ambiente a partir de arquivos .env no início da aplicação.",
        description: "\
`dotenvy` é a continuação moderna e auditada do clássico `dotenv`, facilitando carregar configurações locais de desenvolvimento para `std::env`.",
        key_types: &["dotenv", "from_filename", "var"],
        key_methods: &[
            "dotenvy::dotenv()",
            "dotenvy::var(\"KEY\")",
        ],
        example_code: r#"// Cargo.toml: dotenvy = "0.15"
// Arquivo .env na pasta do projeto (NUNCA envie para o GitHub):
//   DATABASE_URL=sqlite://dados.db
//   PORTA=8080
use std::env;

fn main() {
    // Carrega o .env sem sobrescrever variáveis que já existem no sistema
    match dotenvy::dotenv() {
        Ok(caminho) => println!("variáveis lidas de {}", caminho.display()),
        Err(_) => println!("sem arquivo .env (usando só o ambiente)"),
    }

    let banco = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite::memory:".into());
    let porta: u16 = env::var("PORTA").ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
    println!("banco = {banco}, porta = {porta}");

    // Variável obrigatória: falha com mensagem clara
    match dotenvy::var("API_KEY") {
        Ok(_) => println!("API_KEY presente (nunca imprima o valor!)"),
        Err(_) => eprintln!("defina API_KEY no .env"),
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"dotenvy = "0.15""#),
        docs_url: "https://docs.rs/dotenvy/latest/dotenvy/",
    },
    RustLibItem {
        id: "crate_crossterm",
        name: "crossterm",
        category: LibCategory::Gui,
        summary: "Manipulação avançada de terminal multiplataforma (Windows e Unix): modo raw, controle de cursor e eventos.",
        description: "\
`crossterm` é o motor por trás de gerenciadores TUI modernos como Ratatui e Yazi.
Permite ler teclas em tempo real sem esperar Enter, mover o cursor para qualquer coordenada (x, y) e desenhar interfaces completas.",
        key_types: &["terminal::enable_raw_mode", "event::read", "cursor::MoveTo", "style::Print"],
        key_methods: &[
            "execute!(stdout, MoveTo(x, y))",
            "event::poll(duration)",
            "event::read()",
        ],
        example_code: r#"// Cargo.toml: crossterm = "0.28"
use crossterm::{
    cursor, event::{self, Event, KeyCode}, execute, style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};

fn main() -> std::io::Result<()> {
    let mut saida = stdout();
    terminal::enable_raw_mode()?; // teclas chegam uma a uma, sem Enter
    execute!(saida, terminal::Clear(ClearType::All), cursor::Hide)?;

    let (mut x, mut y) = (10u16, 5u16);
    loop {
        execute!(
            saida,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0),
            Print("Setas movem o @, q sai"),
            cursor::MoveTo(x, y),
            SetForegroundColor(Color::Yellow),
            Print("@"),
            ResetColor
        )?;
        saida.flush()?;
        if let Event::Key(tecla) = event::read()? {
            match tecla.code {
                KeyCode::Char('q') => break,
                KeyCode::Left => x = x.saturating_sub(1),
                KeyCode::Right => x += 1,
                KeyCode::Up => y = y.saturating_sub(1),
                KeyCode::Down => y += 1,
                _ => {}
            }
        }
    }
    execute!(saida, cursor::Show)?;
    terminal::disable_raw_mode()
}
"#,
        is_std: false,
        cargo_dep: Some(r#"crossterm = "0.28""#),
        docs_url: "https://docs.rs/crossterm/latest/crossterm/",
    },
    RustLibItem {
        id: "crate_walkdir",
        name: "walkdir",
        category: LibCategory::FsIo,
        summary: "Varredura e percorrimento recursivo de pastas no sistema de arquivos com alto desempenho e filtros.",
        description: "\
`walkdir` permite iterar recursivamente sobre diretórios de forma eficiente, tratando links simbólicos e erros de permissão graciosamente.",
        key_types: &["WalkDir", "DirEntry", "IntoIter"],
        key_methods: &[
            "WalkDir::new(path)",
            ".max_depth(3)",
            ".into_iter()",
            ".filter_map(Result::ok)",
        ],
        example_code: r#"// Cargo.toml: walkdir = "2"
use std::collections::HashMap;
use walkdir::WalkDir;

fn main() {
    let raiz = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let mut por_extensao: HashMap<String, (usize, u64)> = HashMap::new();
    let mut maiores = Vec::new();

    for entrada in WalkDir::new(&raiz)
        .max_depth(8)
        .into_iter()
        .filter_entry(|e| e.file_name() != "target" && e.file_name() != ".git") // pula pastas pesadas
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let tamanho = entrada.metadata().map(|m| m.len()).unwrap_or(0);
        let ext = entrada.path().extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_else(|| "(sem)".into());
        let reg = por_extensao.entry(ext).or_default();
        reg.0 += 1;
        reg.1 += tamanho;
        maiores.push((tamanho, entrada.into_path()));
    }

    let mut lista: Vec<_> = por_extensao.into_iter().collect();
    lista.sort_by_key(|(_, (_, bytes))| std::cmp::Reverse(*bytes));
    for (ext, (qtd, bytes)) in lista.iter().take(8) {
        println!("{ext:>8}: {qtd:>5} arquivos, {:.1} KB", *bytes as f64 / 1024.0);
    }
    maiores.sort_by_key(|(t, _)| std::cmp::Reverse(*t));
    println!("Maior arquivo: {:?}", maiores.first());
}
"#,
        is_std: false,
        cargo_dep: Some(r#"walkdir = "2.5""#),
        docs_url: "https://docs.rs/walkdir/latest/walkdir/",
    },
    RustLibItem {
        id: "crate_csv",
        name: "csv",
        category: LibCategory::Ecosystem,
        summary: "Processamento de arquivos tabulares CSV em streaming com velocidade extrema e suporte a Serde.",
        description: "\
Desenvolvido pelo criador de `ripgrep`, o crate `csv` processa gigabytes de dados sem estourar a memória RAM.
Converte linhas CSV automaticamente para structs tipadas de Rust e oferece geração de relatórios com zero cópias desnecessárias.",
        key_types: &["Reader", "Writer", "StringRecord", "ByteRecord"],
        key_methods: &[
            "Reader::from_path(path)",
            ".deserialize()",
            "Writer::from_writer(w)",
        ],
        example_code: r#"// Cargo.toml: csv = "1", serde = { version = "1", features = ["derive"] }
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
struct Venda {
    produto: String,
    quantidade: u32,
    preco: f64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dados = "produto,quantidade,preco\nCafé,3,12.50\nPão,10,0.80\nCafé,2,12.50\nLeite,4,5.20\n";

    // Ler: cada linha vira uma struct
    let mut leitor = csv::Reader::from_reader(dados.as_bytes());
    let mut total_por_produto = std::collections::BTreeMap::new();
    for linha in leitor.deserialize() {
        let v: Venda = linha?;
        *total_por_produto.entry(v.produto.clone()).or_insert(0.0) += v.quantidade as f64 * v.preco;
    }
    for (p, t) in &total_por_produto {
        println!("{p:<6} R$ {t:>7.2}");
    }

    // Escrever: struct vira linha (com cabeçalho automático)
    let mut escritor = csv::Writer::from_writer(vec![]);
    escritor.serialize(Venda { produto: "Total".into(), quantidade: 1, preco: total_por_produto.values().sum() })?;
    println!("{}", String::from_utf8(escritor.into_inner()?)?);
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"csv = "1.3""#),
        docs_url: "https://docs.rs/csv/latest/csv/",
    },
    RustLibItem {
        id: "crate_uuid",
        name: "uuid",
        category: LibCategory::Ecosystem,
        summary: "Geração e validação de identificadores únicos universais (UUIDs v4 aleatórios e v7 temporais).",
        description: "\
`uuid` é o padrão para geração de identificadores únicos no ecossistema Rust, essencial para chaves primárias em bancos de dados e sessões.",
        key_types: &["Uuid", "Builder", "Version"],
        key_methods: &[
            "Uuid::new_v4()",
            "Uuid::now_v7()",
            "Uuid::parse_str(s)",
        ],
        example_code: r#"// Cargo.toml: uuid = { version = "1", features = ["v4", "v7"] }
use uuid::Uuid;

fn main() {
    // v4: totalmente aleatório
    let id = Uuid::new_v4();
    println!("v4: {id}");

    // v7: começa pelo horário, então os IDs ficam em ordem de criação (ótimo em bancos de dados)
    let mut ids: Vec<Uuid> = (0..3).map(|_| Uuid::now_v7()).collect();
    let ordenados = {
        let mut c = ids.clone();
        c.sort();
        c
    };
    println!("v7 já em ordem? {}", ids == ordenados);
    ids.reverse();

    // Converter de/para texto e bytes
    let texto = "67e55044-10b1-426f-9247-bb680e5fe0c8";
    let lido = Uuid::parse_str(texto).expect("UUID inválido");
    println!("versão: {:?}, bytes: {:?}", lido.get_version_num(), &lido.as_bytes()[..4]);
    println!("formato simples: {}", lido.simple());
    println!("UUID inválido? {}", Uuid::parse_str("123").is_err());
}
"#,
        is_std: false,
        cargo_dep: Some(r#"uuid = { version = "1.8", features = ["v4", "v7"] }"#),
        docs_url: "https://docs.rs/uuid/latest/uuid/",
    },
    RustLibItem {
        id: "crate_futures",
        name: "futures",
        category: LibCategory::SyncConcurrency,
        summary: "Abstrações fundamentais e utilitários assíncronos: Stream, Sink, join!, try_join! e FuturesUnordered.",
        description: "\
`futures` é a biblioteca fundamental que define as traits centrais do ecossistema assíncrono de Rust.
Fornece combinadores funcionais para futures e streams, permitindo executar dezenas de tarefas em paralelo com `FuturesUnordered`.",
        key_types: &["Stream", "Sink", "channel", "stream::FuturesUnordered"],
        key_methods: &[
            "join!",
            "try_join!",
            ".next().await",
            "select!",
        ],
        example_code: r#"// Cargo.toml: futures = "0.3", tokio = { version = "1", features = ["full"] }
use futures::future::{join_all, select, Either};
use futures::stream::{self, StreamExt};
use std::time::Duration;

async fn baixar(id: u32) -> String {
    tokio::time::sleep(Duration::from_millis(100 * id as u64)).await;
    format!("arquivo {id}")
}

#[tokio::main]
async fn main() {
    // Espera todas as futures juntas (rodam ao mesmo tempo)
    let todos = join_all((1..=3).map(baixar)).await;
    println!("{todos:?}");

    // Stream com no máximo 2 tarefas em paralelo
    let resultados: Vec<String> = stream::iter(1..=5).map(baixar).buffer_unordered(2).collect().await;
    println!("{resultados:?}");

    // Corrida: a que terminar primeiro ganha
    let rapida = Box::pin(baixar(1));
    let lenta = Box::pin(baixar(5));
    match select(rapida, lenta).await {
        Either::Left((r, _)) => println!("venceu a esquerda: {r}"),
        Either::Right((r, _)) => println!("venceu a direita: {r}"),
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"futures = "0.3""#),
        docs_url: "https://docs.rs/futures/latest/futures/",
    },
    RustLibItem {
        id: "crate_hex",
        name: "hex",
        category: LibCategory::Ecosystem,
        summary: "Codificação e decodificação hexadecimal ultrarrápida de sequências de bytes e hashes.",
        description: "\
`hex` converte buffers binários em representações hexadecimais legíveis e vice-versa.
Possui otimizações de vetorização para processar milhões de hashes por segundo com consumo mínimo de CPU.",
        key_types: &["encode", "decode", "FromHex", "ToHex"],
        key_methods: &[
            "hex::encode(bytes)",
            "hex::decode(string)",
            "hex::encode_upper(bytes)",
        ],
        example_code: r#"// Cargo.toml: hex = "0.4"
fn main() {
    let dados = b"Rust!";
    let codificado = hex::encode(dados);
    println!("{codificado}"); // 5275737421
    println!("{}", hex::encode_upper(dados));

    let volta = hex::decode("5275737421").unwrap();
    println!("{}", String::from_utf8(volta).unwrap());

    // Erro ao decodificar: caractere inválido ou tamanho ímpar
    match hex::decode("abc") {
        Ok(_) => println!("ok"),
        Err(e) => println!("erro: {e}"),
    }

    // Decodificar direto num array de tamanho fixo (ex.: hash SHA-256 de 32 bytes)
    let mut hash = [0u8; 4];
    hex::decode_to_slice("deadbeef", &mut hash).unwrap();
    println!("{hash:?}");

    // Visualização estilo "hexdump"
    for (i, bloco) in b"RRS - Riva Rust Store".chunks(8).enumerate() {
        println!("{:04x}: {:<24} {}", i * 8, hex::encode(bloco), String::from_utf8_lossy(bloco));
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"hex = "0.4""#),
        docs_url: "https://docs.rs/hex/latest/hex/",
    },
    RustLibItem {
        id: "crate_dashmap",
        name: "dashmap",
        category: LibCategory::Collections,
        summary: "HashMap concorrente de alto desempenho baseado em múltiplos shards para evitar contenção de locks.",
        description: "\
`dashmap` oferece uma API similar a `std::collections::HashMap`, mas desenhada para acesso simultâneo por centenas de threads.
Elimina o gargalo de `Mutex` ou `RwLock` globais particionando as chaves em shards independentes.",
        key_types: &["DashMap", "DashSet"],
        key_methods: &[
            "DashMap::new()",
            ".insert(k, v)",
            ".get(&k)",
            ".entry(k)",
            ".remove(&k)",
        ],
        example_code: r#"// Cargo.toml: dashmap = "6"
use dashmap::DashMap;
use std::sync::Arc;
use std::thread;

fn main() {
    // HashMap concorrente: várias threads leem e escrevem sem um Mutex global
    let acessos: Arc<DashMap<String, u32>> = Arc::new(DashMap::new());

    let paginas = ["/", "/loja", "/biblioteca", "/loja", "/", "/loja"];
    let alcas: Vec<_> = (0..4)
        .map(|_| {
            let mapa = Arc::clone(&acessos);
            thread::spawn(move || {
                for p in paginas {
                    *mapa.entry(p.to_string()).or_insert(0) += 1;
                }
            })
        })
        .collect();
    for a in alcas {
        a.join().unwrap();
    }

    for item in acessos.iter() {
        println!("{:<12} {} acessos", item.key(), item.value());
    }
    if let Some(mut v) = acessos.get_mut("/") {
        *v = 0; // zera um contador
    }
    acessos.retain(|_, v| *v > 0);
    println!("restam {} páginas", acessos.len());
}
"#,
        is_std: false,
        cargo_dep: Some(r#"dashmap = "6.0""#),
        docs_url: "https://docs.rs/dashmap/latest/dashmap/",
    },
    RustLibItem {
        id: "crate_crossbeam",
        name: "crossbeam",
        category: LibCategory::SyncConcurrency,
        summary: "Ferramental avançado de concorrência: canais mpmc, scoped threads e estruturas lock-free.",
        description: "\
`crossbeam` é a fundação para sistemas paralelos complexos em Rust.
Fornece scoped threads (threads que emprestam variáveis da pilha com segurança), canais multi-produtor multi-consumidor de baixa latência e coleções atômicas.",
        key_types: &["channel::unbounded", "channel::bounded", "scope", "epoch"],
        key_methods: &[
            "channel::unbounded()",
            "scope(|s| s.spawn(...))",
            "select!",
        ],
        example_code: r#"// Cargo.toml: crossbeam = "0.8"
use crossbeam::channel::{select, unbounded};
use crossbeam::thread;
use std::time::Duration;

fn main() {
    // Threads com escopo: podem pegar variáveis emprestadas da pilha
    let numeros = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let soma: i32 = thread::scope(|s| {
        let (a, b) = numeros.split_at(numeros.len() / 2);
        let h1 = s.spawn(|_| a.iter().sum::<i32>());
        let h2 = s.spawn(|_| b.iter().sum::<i32>());
        h1.join().unwrap() + h2.join().unwrap()
    })
    .unwrap();
    println!("soma = {soma}");

    // select!: espera o primeiro de vários canais
    let (tx_rapido, rx_rapido) = unbounded();
    let (tx_lento, rx_lento) = unbounded();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        tx_rapido.send("rápido").unwrap();
    });
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        tx_lento.send("lento").unwrap();
    });
    select! {
        recv(rx_rapido) -> msg => println!("chegou: {:?}", msg),
        recv(rx_lento) -> msg => println!("chegou: {:?}", msg),
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"crossbeam = "0.8""#),
        docs_url: "https://docs.rs/crossbeam/latest/crossbeam/",
    },
    RustLibItem {
        id: "crate_itertools",
        name: "itertools",
        category: LibCategory::Collections,
        summary: "Mais de 100 adaptadores e métodos utilitários extras para enriquecer os iteradores de Rust.",
        description: "\
`itertools` amplia a Standard Library com recursos expressivos como `.unique()`, `.sorted()`, `.group_by()`, `.combinations()` e `.join()`.
Permite escrever processamentos complexos em estilo funcional elegante com abstrações de custo zero.",
        key_types: &["Itertools", "GroupBy", "Chunks"],
        key_methods: &[
            ".unique()",
            ".sorted()",
            ".group_by()",
            ".combinations(k)",
            ".join(\", \")",
        ],
        example_code: r#"// Cargo.toml: itertools = "0.13"
use itertools::Itertools;

fn main() {
    let notas = [("Ana", 9.0), ("Bruno", 6.5), ("Ana", 7.5), ("Carla", 8.0), ("Bruno", 9.5)];

    // Agrupar (precisa estar ordenado pela chave)
    for (aluno, grupo) in &notas.iter().sorted_by_key(|(n, _)| *n).chunk_by(|(n, _)| *n) {
        let lista: Vec<f64> = grupo.map(|(_, nota)| *nota).collect();
        println!("{aluno}: {lista:?}");
    }

    // join, unique, combinações e produto cartesiano
    println!("{}", ["a", "b", "c"].iter().join(" | "));
    println!("{:?}", [3, 1, 3, 2, 1].iter().unique().collect_vec());
    println!("pares: {:?}", (1..=4).combinations(2).collect_vec());
    println!("produto: {:?}", (1..=2).cartesian_product(['x', 'y']).collect_vec());

    // minmax de uma vez só e janelas de 3
    let v = [5, 2, 9, 1, 7];
    println!("{:?}", v.iter().minmax());
    for (a, b, c) in v.iter().tuple_windows() {
        println!("média móvel: {:.1}", (a + b + c) as f64 / 3.0);
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"itertools = "0.13""#),
        docs_url: "https://docs.rs/itertools/latest/itertools/",
    },
    RustLibItem {
        id: "crate_image",
        name: "image",
        category: LibCategory::Ecosystem,
        summary: "Processamento de imagens em Rust puro: carregamento, redimensionamento e gravação em PNG, JPEG, WebP e GIF.",
        description: "\
`image` é o padrão de facto para manipulação gráfica e carregamento de texturas em Rust.
Oferece buffers de pixels tipados (`RgbaImage`, `RgbImage`), conversão de formatos e algoritmos de amostragem de alta qualidade sem depender de C/C++.",
        key_types: &["DynamicImage", "RgbaImage", "GenericImageView", "imageops"],
        key_methods: &[
            "image::open(path)",
            ".resize(w, h, filter)",
            ".save(dest)",
            ".dimensions()",
        ],
        example_code: r#"// Cargo.toml: image = "0.25"
use image::{imageops::FilterType, GenericImageView, ImageBuffer, Rgb};

fn main() -> Result<(), image::ImageError> {
    // Gerar uma imagem do zero: degradê com um círculo
    let (l, a) = (256u32, 256u32);
    let img = ImageBuffer::from_fn(l, a, |x, y| {
        let dentro = (x as i32 - 128).pow(2) + (y as i32 - 128).pow(2) < 80 * 80;
        if dentro { Rgb([220u8, 105, 30]) } else { Rgb([x as u8, y as u8, 160]) }
    });
    let caminho = std::env::temp_dir().join("rrs_degrade.png");
    img.save(&caminho)?;
    println!("salva em {}", caminho.display());

    // Abrir, redimensionar, girar, escala de cinza
    let foto = image::open(&caminho)?;
    let (w, h) = foto.dimensions();
    println!("tamanho: {w}x{h}");
    let miniatura = foto.resize(64, 64, FilterType::Lanczos3).rotate90().grayscale();
    miniatura.save(std::env::temp_dir().join("rrs_mini.png"))?;

    // Ler um pixel
    let p = foto.get_pixel(128, 128);
    println!("pixel do centro: {:?}", p.0);
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"image = "0.25""#),
        docs_url: "https://docs.rs/image/latest/image/",
    },
    RustLibItem {
        id: "crate_rodio",
        name: "rodio",
        category: LibCategory::GameDev,
        summary: "Reprodução de áudio, trilhas sonoras e efeitos em Rust puro multiplataforma (MP3, WAV, OGG, FLAC).",
        description: "\
`rodio` simplifica a reprodução sonora em jogos, ferramentas de notificação e reprodutores multimídia.
Baseado no CPAL, gerencia saídas de áudio no Windows, Linux e macOS com controle de volume, canais independentes e efeitos espaciais.",
        key_types: &["OutputStream", "Sink", "Decoder", "Source"],
        key_methods: &[
            "OutputStream::try_default()",
            "Sink::try_new(&stream)",
            ".append(source)",
            ".set_volume()",
        ],
        example_code: r#"// Cargo.toml: rodio = "0.19"
use rodio::source::{SineWave, Source};
use rodio::{Decoder, OutputStream, Sink};
use std::time::Duration;

fn main() {
    let (_stream, saida) = OutputStream::try_default().expect("sem dispositivo de áudio");
    let sink = Sink::try_new(&saida).unwrap();

    // Toca uma escala com ondas senoidais (sem arquivo nenhum)
    for freq in [261.63, 293.66, 329.63, 349.23, 392.00] {
        let nota = SineWave::new(freq).take_duration(Duration::from_millis(250)).amplify(0.2);
        sink.append(nota);
    }

    // Tocar um arquivo MP3/WAV/OGG/FLAC
    if let Ok(arquivo) = std::fs::File::open("musica.mp3") {
        let fonte = Decoder::new(std::io::BufReader::new(arquivo)).unwrap();
        sink.append(fonte.fade_in(Duration::from_secs(2)));
    }

    sink.set_volume(0.8);
    sink.sleep_until_end(); // espera a fila de sons acabar
}
"#,
        is_std: false,
        cargo_dep: Some(r#"rodio = "0.19""#),
        docs_url: "https://docs.rs/rodio/latest/rodio/",
    },
    RustLibItem {
        id: "crate_thiserror",
        name: "thiserror",
        category: LibCategory::Traits,
        summary: "Macro derive padrão da indústria para implementar tipos de erro customizados expressivos com zero esforço.",
        description: "\
`thiserror` elimina o código repetitivo de implementar `std::fmt::Display` e `std::error::Error`.
Permite formatar mensagens com anotações `#[error(\"...\")]`, encadear fontes de erro com `#[from]` e manter erros tipados e limpos.",
        key_types: &["#[derive(Error)]", "#[error(\"...\")]", "#[from]"],
        key_methods: &[
            "#[error(\"...\")]",
            "#[from] std::io::Error",
            "#[source]",
        ],
        example_code: r#"// Cargo.toml: thiserror = "1"
use thiserror::Error;

#[derive(Debug, Error)]
enum ErroConfig {
    #[error("arquivo de configuração não encontrado: {0}")]
    NaoEncontrado(String),

    #[error("valor inválido para `{campo}`: {valor}")]
    ValorInvalido { campo: String, valor: String },

    #[error("erro de leitura")]
    Io(#[from] std::io::Error), // converte io::Error automaticamente com `?`

    #[error("porta fora do intervalo")]
    Porta(#[from] std::num::ParseIntError),
}

fn ler_porta(texto: &str) -> Result<u16, ErroConfig> {
    if texto.is_empty() {
        return Err(ErroConfig::ValorInvalido { campo: "porta".into(), valor: "(vazio)".into() });
    }
    Ok(texto.parse::<u16>()?)
}

fn carregar(caminho: &str) -> Result<String, ErroConfig> {
    if !std::path::Path::new(caminho).exists() {
        return Err(ErroConfig::NaoEncontrado(caminho.into()));
    }
    Ok(std::fs::read_to_string(caminho)?)
}

fn main() {
    for t in ["8080", "", "99999"] {
        match ler_porta(t) {
            Ok(p) => println!("porta {p}"),
            Err(e) => println!("erro: {e}"),
        }
    }
    if let Err(e) = carregar("nao_existe.toml") {
        println!("erro: {e}");
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"thiserror = "1.0""#),
        docs_url: "https://docs.rs/thiserror/latest/thiserror/",
    },
    RustLibItem {
        id: "crate_tracing",
        name: "tracing",
        category: LibCategory::SystemOs,
        summary: "Instrumentação estruturada, spans assíncronos e telemetria para diagnóstico em produção.",
        description: "\
Mantido pela equipe do Tokio, `tracing` é o sucessor moderno do crate `log`.
Projetado especificamente para código assíncrono, vincula eventos a spans contextuais para rastrear o fluxo de requisições inteiras através de múltiplas tarefas e threads.",
        key_types: &["info!", "warn!", "error!", "span!", "Level"],
        key_methods: &[
            "tracing_subscriber::fmt::init()",
            "info!(\"mensagem\", campo = valor)",
            "span!(Level::INFO, \"nome\")",
        ],
        example_code: r#"// Cargo.toml: tracing = "0.1", tracing-subscriber = "0.3"
use tracing::{debug, error, info, instrument, warn, Level};

#[derive(Debug)]
struct Pedido {
    id: u32,
    valor: f64,
}

// #[instrument] cria um "span": todo log de dentro mostra os argumentos
#[instrument]
fn processar(pedido: &Pedido) -> Result<(), String> {
    debug!("validando");
    if pedido.valor <= 0.0 {
        warn!(valor = pedido.valor, "valor suspeito");
        return Err("valor inválido".into());
    }
    info!(total = pedido.valor * 1.1, "pedido aprovado");
    Ok(())
}

fn main() {
    tracing_subscriber::fmt().with_max_level(Level::DEBUG).with_target(false).init();

    info!(versao = "0.4.0", "aplicativo iniciado");
    for p in [Pedido { id: 1, valor: 50.0 }, Pedido { id: 2, valor: -3.0 }] {
        if let Err(e) = processar(&p) {
            error!(pedido = p.id, erro = %e, "falhou");
        }
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"tracing = "0.1""#),
        docs_url: "https://docs.rs/tracing/latest/tracing/",
    },
    RustLibItem {
        id: "crate_ratatui",
        name: "ratatui",
        category: LibCategory::Gui,
        summary: "Framework moderno para construção de interfaces ricas de terminal (TUI) com widgets e layout responsivo.",
        description: "\
Sucessor espiritual e fork mantido ativamente do tui-rs. O Ratatui permite desenhar dashboards, exploradores de arquivos \
e ferramentas interativas no terminal com suporte a cores truecolor, mouse, layouts flexíveis e integração nativa com crossterm.",
        key_types: &["Terminal", "Frame", "Layout", "Block", "Paragraph", "List", "Table"],
        key_methods: &[
            "Terminal::new(backend)",
            "terminal.draw(|f| ...)",
            "Layout::default().constraints(...)",
        ],
        example_code: r#"// Cargo.toml: ratatui = "0.28", crossterm = "0.28"
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Gauge, List, Paragraph},
};

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init(); // entra no modo tela cheia
    let mut progresso = 0u16;
    loop {
        terminal.draw(|f| {
            let [topo, meio, base] = Layout::vertical([Constraint::Length(3), Constraint::Min(5), Constraint::Length(3)]).areas(f.area());
            f.render_widget(Paragraph::new("Painel da RRS (q sai, + avança)").block(Block::default().borders(Borders::ALL)), topo);
            f.render_widget(
                List::new(["cargo build", "cargo test", "cargo clippy"]).block(Block::default().title("Tarefas").borders(Borders::ALL)),
                meio,
            );
            f.render_widget(
                Gauge::default().block(Block::default().borders(Borders::ALL)).gauge_style(Style::default().fg(Color::Green)).percent(progresso),
                base,
            );
        })?;
        if let Event::Key(k) = event::read()? {
            match k.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('+') => progresso = (progresso + 10).min(100),
                _ => {}
            }
        }
    }
    ratatui::restore();
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"ratatui = "0.28""#),
        docs_url: "https://docs.rs/ratatui/latest/ratatui/",
    },
    RustLibItem {
        id: "crate_hyper",
        name: "hyper",
        category: LibCategory::Net,
        summary: "Biblioteca HTTP/1.1 e HTTP/2 assíncrona, robusta e de alta performance que alimenta boa parte da web em Rust.",
        description: "\
Implementação fundacional de HTTP em Rust puro, mantida pelo time Tokio. Serve como motor subjacente para frameworks de alto nível \
como Axum e Reqwest, oferecendo controle cirúrgico sobre conexões, headers, multiplexação HTTP/2 e streaming de buffers.",
        key_types: &["Request<Incoming>", "Response<BoxBody>", "client::conn::http1", "server::conn::http2"],
        key_methods: &[
            "Builder::new()",
            "serve_connection()",
            "send_request()",
        ],
        example_code: r#"// Cargo.toml: hyper = { version = "1", features = ["full"] }, hyper-util = { version = "0.1", features = ["full"] },
//             http-body-util = "0.1", tokio = { version = "1", features = ["full"] }
use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;

async fn rotas(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let resposta = match (req.method(), req.uri().path()) {
        (&Method::GET, "/") => Response::new(Full::new(Bytes::from("Olá do hyper!"))),
        (&Method::GET, "/saude") => Response::new(Full::new(Bytes::from("ok"))),
        _ => {
            let mut r = Response::new(Full::new(Bytes::from("não encontrado")));
            *r.status_mut() = StatusCode::NOT_FOUND;
            r
        }
    };
    Ok(resposta)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("http://127.0.0.1:3000");
    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            let _ = http1::Builder::new().serve_connection(TokioIo::new(stream), service_fn(rotas)).await;
        });
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"hyper = { version = "1.0", features = ["full"] }"#),
        docs_url: "https://docs.rs/hyper/latest/hyper/",
    },
    RustLibItem {
        id: "crate_tonic",
        name: "tonic",
        category: LibCategory::Net,
        summary: "Implementação nativa de gRPC sobre HTTP/2 com geração automática de código a partir de Protocol Buffers.",
        description: "\
Construído sobre Tokio, Prost e Hyper, o Tonic fornece suporte completo a gRPC de nível de produção. \
Suporta chamadas unárias, streaming de cliente, streaming de servidor, streaming bidirecional e TLS.",
        key_types: &["Request<T>", "Response<T>", "Status", "transport::Server", "transport::Channel"],
        key_methods: &[
            "Server::builder()",
            "add_service()",
            "serve()",
            "Channel::from_static()",
        ],
        example_code: r#"// Cargo.toml: tonic = "0.12", prost = "0.13", tokio = { version = "1", features = ["full"] }
// build.rs: tonic_build::compile_protos("proto/saudacao.proto")?;
// proto/saudacao.proto:
//   syntax = "proto3"; package saudacao;
//   service Saudador { rpc Saudar (Pedido) returns (Resposta); }
//   message Pedido { string nome = 1; }  message Resposta { string mensagem = 1; }
pub mod saudacao {
    tonic::include_proto!("saudacao"); // código gerado a partir do .proto
}
use saudacao::saudador_server::{Saudador, SaudadorServer};
use saudacao::{Pedido, Resposta};
use tonic::{transport::Server, Request, Response, Status};

#[derive(Default)]
struct MeuSaudador;

#[tonic::async_trait]
impl Saudador for MeuSaudador {
    async fn saudar(&self, pedido: Request<Pedido>) -> Result<Response<Resposta>, Status> {
        let nome = pedido.into_inner().nome;
        if nome.is_empty() {
            return Err(Status::invalid_argument("nome vazio"));
        }
        Ok(Response::new(Resposta { mensagem: format!("Olá, {nome}!") }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let endereco = "127.0.0.1:50051".parse()?;
    println!("servidor gRPC em {endereco}");
    Server::builder().add_service(SaudadorServer::new(MeuSaudador)).serve(endereco).await?;
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"tonic = "0.12""#),
        docs_url: "https://docs.rs/tonic/latest/tonic/",
    },
    RustLibItem {
        id: "crate_diesel",
        name: "diesel",
        category: LibCategory::Database,
        summary: "ORM e construtor de consultas seguro contra falhas em tempo de compilação para Postgres, MySQL e SQLite.",
        description: "\
O Diesel elimina erros comuns de SQL ao garantir em tempo de compilação que suas consultas sejam sintaticamente válidas \
e correspondam aos tipos do seu banco. Gera migrações seguras e código com zero custo de abstração.",
        key_types: &["PgConnection", "SqliteConnection", "QueryDsl", "RunQueryDsl", "Insertable"],
        key_methods: &[
            "establish()",
            "select()",
            "filter()",
            "load()",
            "execute()",
        ],
        example_code: r#"// Cargo.toml: diesel = { version = "2", features = ["sqlite"] }
// O módulo `schema` normalmente é gerado pelo `diesel migration run`:
mod schema {
    diesel::table! {
        tarefas (id) {
            id -> Integer,
            titulo -> Text,
            feita -> Bool,
        }
    }
}
use diesel::prelude::*;
use schema::tarefas;

#[derive(Queryable, Selectable, Debug)]
#[diesel(table_name = tarefas)]
struct Tarefa {
    id: i32,
    titulo: String,
    feita: bool,
}

#[derive(Insertable)]
#[diesel(table_name = tarefas)]
struct NovaTarefa<'a> {
    titulo: &'a str,
    feita: bool,
}

fn main() -> QueryResult<()> {
    let mut conn = SqliteConnection::establish(":memory:").expect("banco");
    diesel::sql_query("CREATE TABLE tarefas (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL, feita BOOLEAN NOT NULL)")
        .execute(&mut conn)?;

    diesel::insert_into(tarefas::table)
        .values(&vec![NovaTarefa { titulo: "Estudar Diesel", feita: false }, NovaTarefa { titulo: "Revisar PR", feita: true }])
        .execute(&mut conn)?;

    diesel::update(tarefas::table.filter(tarefas::titulo.eq("Estudar Diesel"))).set(tarefas::feita.eq(true)).execute(&mut conn)?;

    let todas: Vec<Tarefa> = tarefas::table.select(Tarefa::as_select()).order(tarefas::id).load(&mut conn)?;
    println!("{todas:#?}");
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"diesel = { version = "2.2", features = ["postgres"] }"#),
        docs_url: "https://docs.rs/diesel/latest/diesel/",
    },
    RustLibItem {
        id: "crate_sea_orm",
        name: "sea-orm",
        category: LibCategory::Database,
        summary: "ORM relacional 100% assíncrono e dinâmico construído sobre SQLx para arquiteturas de microsserviços.",
        description: "\
Projetado desde o início para Rust assíncrono (Tokio e async-std). Oferece tipagem estática elegante para entidades, \
suporte a relacionamentos 1-to-N e N-to-N, paginação integrada e migrações fluentes com suporte a Postgres, MySQL e SQLite.",
        key_types: &["Database", "EntityTrait", "ActiveModelTrait", "Select", "DatabaseConnection"],
        key_methods: &[
            "Database::connect()",
            "Entity::find()",
            "ActiveModel::insert()",
            "filter()",
        ],
        example_code: r#"// Cargo.toml: sea-orm = { version = "1", features = ["sqlx-sqlite", "runtime-tokio-rustls", "macros"] },
//             tokio = { version = "1", features = ["full"] }
mod produto {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "produto")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub nome: String,
        pub preco: f64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
use sea_orm::{ActiveModelTrait, ConnectionTrait, Database, EntityTrait, QueryFilter, ColumnTrait, Schema, Set};

#[tokio::main]
async fn main() -> Result<(), sea_orm::DbErr> {
    let db = Database::connect("sqlite::memory:").await?;
    let esquema = Schema::new(db.get_database_backend());
    db.execute(db.get_database_backend().build(&esquema.create_table_from_entity(produto::Entity))).await?;

    for (nome, preco) in [("Teclado", 199.9), ("Mouse", 89.0), ("Monitor", 1299.0)] {
        produto::ActiveModel { nome: Set(nome.into()), preco: Set(preco), ..Default::default() }.insert(&db).await?;
    }

    let baratos = produto::Entity::find().filter(produto::Column::Preco.lt(200.0)).all(&db).await?;
    for p in baratos {
        println!("{} — R$ {:.2}", p.nome, p.preco);
    }
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"sea-orm = { version = "1.0", features = ["sqlx-postgres", "runtime-tokio-rustls"] }"#),
        docs_url: "https://docs.rs/sea-orm/latest/sea_orm/",
    },
    RustLibItem {
        id: "crate_polars",
        name: "polars",
        category: LibCategory::Data,
        summary: "Biblioteca de DataFrames ultrarrápida com execução vetorizada e motor de consulta Lazy com Apache Arrow.",
        description: "\
Escrito do zero em Rust, o Polars é uma das ferramentas analíticas mais velozes do mundo. \
Fornece API de DataFrames no estilo Pandas/R, mas com paralelismo automático multi-thread via Rayon e otimizador de plano lazy.",
        key_types: &["DataFrame", "Series", "LazyFrame", "col", "lit", "Expr"],
        key_methods: &[
            "df.lazy()",
            ".filter()",
            ".group_by()",
            ".agg()",
            ".collect()",
        ],
        example_code: r#"// Cargo.toml: polars = { version = "0.43", features = ["lazy"] }
use polars::prelude::*;

fn main() -> PolarsResult<()> {
    let df = df! {
        "cidade" => ["Curitiba", "Londrina", "Curitiba", "Maringá", "Londrina"],
        "mes" => [1, 1, 2, 2, 2],
        "vendas" => [120.0, 80.5, 150.0, 60.0, 95.5],
    }?;
    println!("{df}");

    // Consulta "lazy": o polars otimiza tudo antes de executar
    let resumo = df
        .clone()
        .lazy()
        .group_by([col("cidade")])
        .agg([col("vendas").sum().alias("total"), col("vendas").mean().alias("media"), col("vendas").count().alias("qtd")])
        .sort(["total"], SortMultipleOptions::default().with_order_descending(true))
        .collect()?;
    println!("{resumo}");

    let fev = df.lazy().filter(col("mes").eq(lit(2))).select([col("cidade"), col("vendas")]).collect()?;
    println!("Fevereiro:\n{fev}");
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"polars = { version = "0.43", features = ["lazy"] }"#),
        docs_url: "https://docs.rs/polars/latest/polars/",
    },
    RustLibItem {
        id: "crate_ndarray",
        name: "ndarray",
        category: LibCategory::Data,
        summary: "Arrays n-dimensionais com suporte a álgebra linear, fatiamento dimensional e computação numérica estilo NumPy.",
        description: "\
A espinha dorsal científica de Rust. Fornece tipos Array1, Array2, ArrayD genéricos com fatiamento eficiente, \
broadcasting, operações elemento a elemento e aceleração BLAS/LAPACK opcional.",
        key_types: &["Array", "Array1", "Array2", "ArrayView", "s!", "Axis"],
        key_methods: &[
            "Array::zeros()",
            "Array::from_vec()",
            ".slice()",
            ".dot()",
            ".mapv()",
        ],
        example_code: r#"// Cargo.toml: ndarray = "0.16"
use ndarray::{array, s, Array2, Axis};

fn main() {
    let a = array![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]; // matriz 2x3
    let b = Array2::<f64>::eye(3); // identidade 3x3
    println!("a:\n{a}\nformato: {:?}", a.shape());

    // Multiplicação de matrizes e operações elemento a elemento
    let produto = a.dot(&b);
    let dobro = &a * 2.0;
    println!("a·I =\n{produto}\n2a =\n{dobro}");

    // Fatias, médias por eixo, transposta
    println!("coluna 1: {}", a.slice(s![.., 1]));
    println!("média das linhas: {}", a.mean_axis(Axis(1)).unwrap());
    println!("transposta:\n{}", a.t());

    // Construir por função
    let tabuada = Array2::from_shape_fn((5, 5), |(i, j)| ((i + 1) * (j + 1)) as f64);
    println!("tabuada:\n{tabuada}");
    println!("soma total: {}", tabuada.sum());
}
"#,
        is_std: false,
        cargo_dep: Some(r#"ndarray = "0.16""#),
        docs_url: "https://docs.rs/ndarray/latest/ndarray/",
    },
    RustLibItem {
        id: "crate_candle_core",
        name: "candle-core",
        category: LibCategory::Data,
        summary: "Framework minimalista de Machine Learning e Deep Learning da Hugging Face focado em inferência e leveza.",
        description: "\
Criado pela Hugging Face para rodar modelos modernos de IA (Llama, Whisper, Stable Diffusion, etc.) \
com baixo consumo de memória e sem o peso do PyTorch/libtorch. Suporta aceleração CUDA, Metal e CPU com AVX/NEON.",
        key_types: &["Tensor", "Device", "DType", "Shape", "VarMap"],
        key_methods: &[
            "Tensor::new()",
            "Tensor::zeros()",
            ".matmul()",
            ".to_device()",
            ".forward()",
        ],
        example_code: r#"// Cargo.toml: candle-core = "0.7"
use candle_core::{DType, Device, Tensor};

fn main() -> candle_core::Result<()> {
    let dispositivo = Device::Cpu; // ou Device::new_cuda(0)? com placa NVIDIA

    let a = Tensor::new(&[[1f32, 2., 3.], [4., 5., 6.]], &dispositivo)?; // 2x3
    let b = Tensor::new(&[[1f32, 0.], [0., 1.], [1., 1.]], &dispositivo)?; // 3x2
    let c = a.matmul(&b)?; // 2x2
    println!("a × b =\n{c}");

    // Operações típicas de redes neurais
    let x = Tensor::randn(0f32, 1., (4, 8), &dispositivo)?;
    let ativado = x.relu()?;
    let probabilidades = candle_core::Tensor::exp(&ativado)?.broadcast_div(&ativado.exp()?.sum_keepdim(1)?)?; // softmax
    println!("formato: {:?}, soma da 1ª linha ≈ {:.3}", probabilidades.dims(), probabilidades.get(0)?.sum_all()?.to_scalar::<f32>()?);

    let zeros = Tensor::zeros((2, 2), DType::F32, &dispositivo)?;
    println!("zeros:\n{zeros}");
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"candle-core = "0.7""#),
        docs_url: "https://docs.rs/candle-core/latest/candle_core/",
    },
    RustLibItem {
        id: "crate_rustls",
        name: "rustls",
        category: LibCategory::Security,
        summary: "Biblioteca TLS (Transport Layer Security) moderna, segura por design e escrita inteiramente em Rust puro.",
        description: "\
Alternativa moderna e imune a vulnerabilidades de memória comuns do OpenSSL. Suporta TLS 1.2 e TLS 1.3, \
criptografia rápida com ring ou aws-lc-rs e é usada por projetos de grande porte como curl, Caddy e Linkerd.",
        key_types: &["ClientConfig", "ServerConfig", "Stream", "CertificateDer", "PrivateKeyDer"],
        key_methods: &[
            "ClientConfig::builder()",
            "with_root_certificates()",
            "connect()",
        ],
        example_code: r#"// Cargo.toml: rustls = "0.23", webpki-roots = "0.26"
// Cliente HTTPS "na unha": TLS em Rust puro, sem OpenSSL.
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut raizes = rustls::RootCertStore::empty();
    raizes.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()); // certificados confiáveis

    let config = rustls::ClientConfig::builder().with_root_certificates(raizes).with_no_client_auth();
    let servidor = "www.rust-lang.org".try_into()?;
    let mut conexao = rustls::ClientConnection::new(Arc::new(config), servidor)?;
    let mut tcp = TcpStream::connect("www.rust-lang.org:443")?;
    let mut tls = rustls::Stream::new(&mut conexao, &mut tcp);

    tls.write_all(b"GET / HTTP/1.1\r\nHost: www.rust-lang.org\r\nConnection: close\r\n\r\n")?;
    let mut resposta = Vec::new();
    tls.read_to_end(&mut resposta)?;

    let texto = String::from_utf8_lossy(&resposta);
    println!("{}", texto.lines().next().unwrap_or("")); // HTTP/1.1 200 OK
    if let Some(cifra) = conexao.negotiated_cipher_suite() {
        println!("cifra negociada: {:?}", cifra.suite());
    }
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"rustls = "0.23""#),
        docs_url: "https://docs.rs/rustls/latest/rustls/",
    },
    RustLibItem {
        id: "crate_ring",
        name: "ring",
        category: LibCategory::Security,
        summary: "Operações criptográficas focadas em segurança, primitivas rápidas (AES, ChaCha20, SHA, Ed25519) e tempo constante.",
        description: "\
Implementação focada em criptografia de chaves públicas, criptografia simétrica e assinaturas digitais \
com resistência comprovada a ataques de temporização (constant-time execution). Núcleo criptográfico do ecossistema.",
        key_types: &["digest::Digest", "signature::Ed25519KeyPair", "aead::OpeningKey", "rand::SystemRandom"],
        key_methods: &[
            "digest::digest()",
            "key_pair.sign()",
            "open_in_place()",
            "seal_in_place()",
        ],
        example_code: r#"// Cargo.toml: ring = "0.17"
use ring::rand::{SecureRandom, SystemRandom};
use ring::{aead, digest, hmac, pbkdf2};
use std::num::NonZeroU32;

fn main() {
    let rng = SystemRandom::new();

    // Hash
    let h = digest::digest(&digest::SHA256, b"dados");
    println!("SHA-256: {:02x?}", &h.as_ref()[..8]);

    // HMAC: prova que a mensagem veio de quem tem a chave
    let chave = hmac::Key::generate(hmac::HMAC_SHA256, &rng).unwrap();
    let tag = hmac::sign(&chave, b"pedido #42");
    println!("HMAC confere? {}", hmac::verify(&chave, b"pedido #42", tag.as_ref()).is_ok());

    // Derivar chave de senha (PBKDF2) — nunca guarde senha em texto puro
    let mut sal = [0u8; 16];
    rng.fill(&mut sal).unwrap();
    let mut derivada = [0u8; 32];
    let iteracoes = NonZeroU32::new(600_000).unwrap();
    pbkdf2::derive(pbkdf2::PBKDF2_HMAC_SHA256, iteracoes, &sal, b"minha senha", &mut derivada);

    // Cifrar com AES-256-GCM usando a chave derivada
    let chave_aes = aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_256_GCM, &derivada).unwrap());
    let mut nonce = [0u8; 12];
    rng.fill(&mut nonce).unwrap();
    let mut dados = b"segredo".to_vec();
    chave_aes.seal_in_place_append_tag(aead::Nonce::assume_unique_for_key(nonce), aead::Aad::empty(), &mut dados).unwrap();
    println!("cifrado ({} bytes): {:02x?}", dados.len(), &dados[..8]);
}
"#,
        is_std: false,
        cargo_dep: Some(r#"ring = "0.17""#),
        docs_url: "https://docs.rs/ring/latest/ring/",
    },
    RustLibItem {
        id: "crate_nom",
        name: "nom",
        category: LibCategory::Text,
        summary: "Framework de combinadores de parsers sem alocação, ideal para parsing de protocolos binários e texto.",
        description: "\
O Nom é o padrão de excelência para escrever analisadores sintáticos em Rust sem copiar dados da memória (zero-copy parsing). \
Permite compor pequenos parsers em gramáticas completas de forma legível e com performance máxima.",
        key_types: &["IResult<I, O>", "Parser", "tag", "take_while", "map_res"],
        key_methods: &[
            "nom::bytes::complete::tag()",
            "nom::character::complete::digit1()",
            ".parse()",
        ],
        example_code: r#"// Cargo.toml: nom = "7"
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, digit1, multispace0},
    combinator::map_res,
    multi::fold_many0,
    sequence::{delimited, pair},
    IResult,
};

// Calculadora com parser combinators: expr = termo (('+'|'-') termo)*
fn numero(i: &str) -> IResult<&str, i64> {
    delimited(multispace0, map_res(digit1, str::parse), multispace0)(i)
}

fn fator(i: &str) -> IResult<&str, i64> {
    alt((numero, delimited(delimited(multispace0, char('('), multispace0), expr, delimited(multispace0, char(')'), multispace0))))(i)
}

fn termo(i: &str) -> IResult<&str, i64> {
    let (i, inicio) = fator(i)?;
    fold_many0(pair(alt((tag("*"), tag("/"))), fator), move || inicio, |acc, (op, v)| if op == "*" { acc * v } else { acc / v })(i)
}

fn expr(i: &str) -> IResult<&str, i64> {
    let (i, inicio) = termo(i)?;
    fold_many0(pair(alt((tag("+"), tag("-"))), termo), move || inicio, |acc, (op, v)| if op == "+" { acc + v } else { acc - v })(i)
}

fn main() {
    for conta in ["2 + 3 * 4", "(2 + 3) * 4", "100 / (4 + 1) - 3"] {
        match expr(conta) {
            Ok(("", v)) => println!("{conta} = {v}"),
            Ok((resto, _)) => println!("{conta}: sobrou {resto:?}"),
            Err(e) => println!("{conta}: erro {e}"),
        }
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"nom = "7.1""#),
        docs_url: "https://docs.rs/nom/latest/nom/",
    },
    RustLibItem {
        id: "crate_syn",
        name: "syn",
        category: LibCategory::Ecosystem,
        summary: "Parser completo de sintaxe Rust para análise de código e desenvolvimento de procedural macros robustas.",
        description: "\
Analisa código Rust e o transforma em uma Árvore de Sintaxe Abstrata (AST) tipada. É o crate fundamental sobre o qual \
praticamente todas as macros declarativas (#[derive], macros de atributo) do ecossistema Rust (como Serde e Clap) são criadas.",
        key_types: &["DeriveInput", "ItemStruct", "ItemEnum", "Type", "Expr", "Path"],
        key_methods: &[
            "syn::parse_macro_input!()",
            "syn::parse_str()",
            "syn::parse2()",
        ],
        example_code: r##"// Cargo.toml: syn = { version = "2", features = ["full"] }, quote = "1"
// O syn lê código Rust e devolve a árvore sintática (é o que o Estúdio da RRS usa!)
use syn::{visit::Visit, File, ItemFn};

struct ContaFuncoes {
    nomes: Vec<String>,
}

impl<'ast> Visit<'ast> for ContaFuncoes {
    fn visit_item_fn(&mut self, f: &'ast ItemFn) {
        self.nomes.push(format!("{} ({} parâmetros)", f.sig.ident, f.sig.inputs.len()));
        syn::visit::visit_item_fn(self, f); // continua descendo
    }
}

fn main() {
    let codigo = r#"
        fn somar(a: i32, b: i32) -> i32 { a + b }
        struct Ponto { x: f64, y: f64 }
        fn main() { println!("{}", somar(1, 2)); }
    "#;
    let arvore: File = syn::parse_file(codigo).expect("código inválido");
    println!("{} itens no arquivo", arvore.items.len());

    let mut v = ContaFuncoes { nomes: vec![] };
    v.visit_file(&arvore);
    println!("funções: {:?}", v.nomes);

    match syn::parse_file("fn quebrado( {") {
        Ok(_) => {}
        Err(e) => println!("erro na linha {}: {e}", e.span().start().line),
    }
}
"##,
        is_std: false,
        cargo_dep: Some(r#"syn = { version = "2.0", features = ["full"] }"#),
        docs_url: "https://docs.rs/syn/latest/syn/",
    },
    RustLibItem {
        id: "crate_quote",
        name: "quote",
        category: LibCategory::Ecosystem,
        summary: "Quasi-quoting idiomático para geração limpa de tokens Rust em procedural macros.",
        description: "\
Complemento direto do `syn`. Permite escrever código Rust diretamente dentro da macro quote! { ... } \
interpolando variáveis e tipos da AST de forma intuitiva, convertendo estruturas de dados em tokens válidos para o compilador.",
        key_types: &["quote!", "ToTokens", "TokenStreamExt", "format_ident!"],
        key_methods: &[
            "quote! { ... }",
            "format_ident!(\"{}\", name)",
            ".to_token_stream()",
        ],
        example_code: r#"// Cargo.toml: quote = "1", proc-macro2 = "1", syn = "2"
// O quote gera código Rust (é a base de toda macro procedural, como #[derive(Debug)]).
use quote::{format_ident, quote};

fn main() {
    let tipo = format_ident!("Ponto");
    let campos = ["x", "y", "z"].map(|c| format_ident!("{}", c));

    // Gera uma struct e um método `novo` com repetição #(...)*
    let gerado = quote! {
        #[derive(Debug, Clone, Copy)]
        pub struct #tipo {
            #( pub #campos: f64, )*
        }

        impl #tipo {
            pub fn novo(#( #campos: f64 ),*) -> Self {
                Self { #( #campos ),* }
            }
        }
    };

    // Formata o código gerado para ler (o syn confere que é Rust válido)
    let arquivo: syn::File = syn::parse2(gerado.clone()).expect("gerou código inválido");
    println!("{} itens gerados", arquivo.items.len());
    println!("{gerado}");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"quote = "1.0""#),
        docs_url: "https://docs.rs/quote/latest/quote/",
    },
    RustLibItem {
        id: "crate_notify",
        name: "notify",
        category: LibCategory::FsIo,
        summary: "Monitoramento em tempo real de eventos do sistema de arquivos com suporte nativo entre plataformas.",
        description: "\
Notifica sua aplicação sempre que arquivos ou pastas forem criados, modificados, renomeados ou excluídos. \
Utiliza as APIs de eventos mais eficientes do SO (ReadDirectoryChangesW no Windows, inotify no Linux, FSEvents no macOS).",
        key_types: &["RecommendedWatcher", "Event", "EventKind", "RecursiveMode", "Watcher"],
        key_methods: &[
            "recommended_watcher()",
            "watcher.watch(path, mode)",
            "watcher.unwatch()",
        ],
        example_code: r#"// Cargo.toml: notify = "6"
use notify::{Event, EventKind, RecursiveMode, Result, Watcher};
use std::path::Path;
use std::sync::mpsc;

fn main() -> Result<()> {
    let (tx, rx) = mpsc::channel::<Result<Event>>();
    let mut vigia = notify::recommended_watcher(tx)?;

    let pasta = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    vigia.watch(Path::new(&pasta), RecursiveMode::Recursive)?;
    println!("Vigiando {pasta} (crie, edite ou renomeie arquivos; Ctrl+C sai)");

    for resultado in rx {
        match resultado {
            Ok(evento) => {
                let tipo = match evento.kind {
                    EventKind::Create(_) => "criado",
                    EventKind::Modify(_) => "alterado",
                    EventKind::Remove(_) => "removido",
                    _ => continue,
                };
                for caminho in evento.paths {
                    println!("{tipo:>9}: {}", caminho.display());
                }
            }
            Err(e) => eprintln!("erro: {e}"),
        }
    }
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"notify = "6.1""#),
        docs_url: "https://docs.rs/notify/latest/notify/",
    },
    RustLibItem {
        id: "crate_criterion",
        name: "criterion",
        category: LibCategory::Ecosystem,
        summary: "Microbenchmarking com rigor estatístico, detecção de regressões de desempenho e gráficos detalhados.",
        description: "\
A ferramenta de benchmarking mais avançada de Rust. Isola ruído do sistema operacional com amostragem estatística \
rigorosa (intervalos de confiança, teste t de Student) e detecta variações mínimas de nanosegundos em execuções de código.",
        key_types: &["Criterion", "BenchmarkGroup", "BenchmarkId", "criterion_group!", "criterion_main!"],
        key_methods: &[
            "c.bench_function(\"nome\", |b| b.iter(|| ...))",
            "c.benchmark_group()",
        ],
        example_code: r#"// Cargo.toml: [dev-dependencies] criterion = "0.5"
//             [[bench]] name = "fibonacci"  harness = false
// Arquivo benches/fibonacci.rs — rode com `cargo bench`
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};

fn fib_recursivo(n: u64) -> u64 {
    if n < 2 { n } else { fib_recursivo(n - 1) + fib_recursivo(n - 2) }
}

fn fib_iterativo(n: u64) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

fn comparar(c: &mut Criterion) {
    let mut grupo = c.benchmark_group("fibonacci");
    for n in [10u64, 20] {
        grupo.bench_with_input(BenchmarkId::new("recursivo", n), &n, |b, &n| b.iter(|| fib_recursivo(black_box(n))));
        grupo.bench_with_input(BenchmarkId::new("iterativo", n), &n, |b, &n| b.iter(|| fib_iterativo(black_box(n))));
    }
    grupo.finish();
}

criterion_group!(benches, comparar);
criterion_main!(benches);

"#,
        is_std: false,
        cargo_dep: Some(r#"criterion = "0.5""#),
        docs_url: "https://docs.rs/criterion/latest/criterion/",
    },
    RustLibItem {
        id: "crate_mockall",
        name: "mockall",
        category: LibCategory::Ecosystem,
        summary: "Framework completo para criação de Mocks e stubs em testes unitários com suporte a traits e structs.",
        description: "\
Permite isolar dependências externas como conexões de rede, bancos de dados ou relógios em testes automatizados. \
Gera implementações falsas com #[automock] permitindo configurar expectativas, valores de retorno e contagem de chamadas.",
        key_types: &["#[automock]", "mock!", "Sequence", "Predicate"],
        key_methods: &[
            ".expect()",
            ".returning()",
            ".times()",
            ".with()",
        ],
        example_code: r#"// Cargo.toml: [dev-dependencies] mockall = "0.13"
#[cfg_attr(test, mockall::automock)]
trait Clima {
    fn temperatura(&self, cidade: &str) -> Option<f64>;
}

fn recomendar_roupa(clima: &dyn Clima, cidade: &str) -> &'static str {
    match clima.temperatura(cidade) {
        Some(t) if t < 15.0 => "casaco",
        Some(t) if t < 25.0 => "blusa leve",
        Some(_) => "camiseta",
        None => "sem dados",
    }
}

fn main() {
    struct ClimaFixo;
    impl Clima for ClimaFixo {
        fn temperatura(&self, _: &str) -> Option<f64> {
            Some(12.0)
        }
    }
    println!("Curitiba: {}", recomendar_roupa(&ClimaFixo, "Curitiba"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockall::predicate::eq;

    #[test]
    fn dia_quente_pede_camiseta() {
        let mut falso = MockClima::new();
        falso.expect_temperatura().with(eq("Rio")).times(1).returning(|_| Some(34.0));
        assert_eq!(recomendar_roupa(&falso, "Rio"), "camiseta");
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"mockall = "0.13""#),
        docs_url: "https://docs.rs/mockall/latest/mockall/",
    },
    RustLibItem {
        id: "crate_proptest",
        name: "proptest",
        category: LibCategory::Ecosystem,
        summary: "Testes baseados em propriedades com encolhimento automático de casos de falha (QuickCheck moderno).",
        description: "\
Em vez de testar poucos exemplos manuais, define propriedades lógicas invariantes e gera milhares de entradas \
aleatórias para tentar quebrar seu código. Quando encontra um bug, encolhe (shrink) a entrada até o menor contraexemplo possível.",
        key_types: &["proptest!", "Strategy", "Just", "prop_compose!", "TestRunner"],
        key_methods: &[
            "proptest! { #[test] fn prop_test(val in any::<u32>()) { ... } }",
            "prop_assert!",
        ],
        example_code: r#"// Cargo.toml: [dev-dependencies] proptest = "1"
pub fn inverter(s: &str) -> String {
    s.chars().rev().collect()
}

pub fn ordenar(mut v: Vec<i32>) -> Vec<i32> {
    v.sort();
    v
}

fn main() {
    println!("{}", inverter("Rust"));
    println!("{:?}", ordenar(vec![3, 1, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    // O proptest gera centenas de entradas aleatórias e, se achar uma falha, encolhe até o menor caso.
    proptest! {
        #[test]
        fn inverter_duas_vezes_volta_ao_original(s in ".*") {
            prop_assert_eq!(inverter(&inverter(&s)), s);
        }

        #[test]
        fn ordenar_mantem_tamanho_e_ordem(v in prop::collection::vec(any::<i32>(), 0..100)) {
            let o = ordenar(v.clone());
            prop_assert_eq!(o.len(), v.len());
            prop_assert!(o.windows(2).all(|w| w[0] <= w[1]));
        }
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"proptest = "1.5""#),
        docs_url: "https://docs.rs/proptest/latest/proptest/",
    },
    RustLibItem {
        id: "crate_zeroize",
        name: "zeroize",
        category: LibCategory::Security,
        summary: "Limpeza segura e garantida de segredos em memória contra otimizações agressivas do compilador.",
        description: "\
Compiladores modernos frequentemente descartam instruções que limpam buffers de memória se a variável não for usada em seguida. \
O zeroize utiliza barreiras de memória e código volátil para garantir que senhas, chaves criptográficas e tokens sejam apagados da RAM.",
        key_types: &["Zeroize", "ZeroizeOnDrop", "Zeroizing<Z>"],
        key_methods: &[
            ".zeroize()",
            "Zeroizing::new(secret)",
        ],
        example_code: r#"// Cargo.toml: zeroize = { version = "1", features = ["derive"] }
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

// Apaga a memória da struct quando ela sai de escopo (a senha não fica "sobrando" na RAM)
#[derive(Zeroize, ZeroizeOnDrop)]
struct Credenciais {
    usuario: String,
    senha: String,
}

fn main() {
    {
        let c = Credenciais { usuario: "ana".into(), senha: "s3nh@".into() };
        println!("logando {} ({} caracteres de senha)", c.usuario, c.senha.len());
    } // aqui a memória é zerada antes de ser liberada

    // Zeroizing<T>: embrulha qualquer valor
    let token = Zeroizing::new(String::from("token-secreto"));
    println!("usando token de {} bytes", token.len());

    // Zerar manualmente um buffer
    let mut chave = [0x42u8; 32];
    chave.zeroize();
    assert!(chave.iter().all(|b| *b == 0));
    println!("chave zerada");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"zeroize = { version = "1.8", features = ["derive"] }"#),
        docs_url: "https://docs.rs/zeroize/latest/zeroize/",
    },
    RustLibItem {
        id: "crate_semver",
        name: "semver",
        category: LibCategory::Ecosystem,
        summary: "Análise, validação e comparação de versões seguindo as regras oficiais do Semantic Versioning 2.0.0.",
        description: "\
O mesmo motor que alimenta o Cargo para gerenciar compatibilidade entre versões de pacotes. \
Permite analisar números de versão (major, minor, patch, pre-release) e avaliar operadores de restrição como ^1.2, ~2.0 e >=1.0, <2.0.",
        key_types: &["Version", "VersionReq", "Op", "Prerelease", "BuildMetadata"],
        key_methods: &[
            "Version::parse()",
            "VersionReq::parse()",
            "req.matches(&version)",
        ],
        example_code: r#"// Cargo.toml: semver = "1"
use semver::{Version, VersionReq};

fn main() {
    let instalada = Version::parse("1.4.2").unwrap();
    let candidatas = ["1.4.3", "1.5.0", "2.0.0", "2.0.0-beta.1", "1.3.9"];

    // Regras do Cargo: "^1.4" aceita 1.4.x e 1.y (y >= 4), mas não 2.0
    let compativel = VersionReq::parse("^1.4").unwrap();
    for c in candidatas {
        let v = Version::parse(c).unwrap();
        let mais_nova = v > instalada;
        println!("{c:>13}  compatível={:<5} mais nova={mais_nova}", compativel.matches(&v));
    }

    // A maior versão compatível
    let melhor = candidatas
        .iter()
        .filter_map(|c| Version::parse(c).ok())
        .filter(|v| compativel.matches(v))
        .max();
    println!("atualizar para: {melhor:?}");

    let mut v = instalada.clone();
    v.minor += 1;
    v.patch = 0;
    println!("próxima minor: {v}");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"semver = "1.0""#),
        docs_url: "https://docs.rs/semver/latest/semver/",
    },
    RustLibItem {
        id: "crate_env_logger",
        name: "env_logger",
        category: LibCategory::Ecosystem,
        summary: "Logger configurável via variáveis de ambiente (RUST_LOG) ideal para desenvolvimento e ferramentas CLI.",
        description: "\
Implementação simples e altamente popular para o crate log. Permite habilitar e filtrar saídas de debug ou trace \
em módulos específicos dinamicamente no terminal apenas definindo a variável RUST_LOG=info ou RUST_LOG=meu_crate=debug.",
        key_types: &["Builder", "Env", "Target", "TimestampPrecision"],
        key_methods: &[
            "env_logger::init()",
            "Builder::from_env().init()",
            "Builder::new()",
        ],
        example_code: r#"// Cargo.toml: log = "0.4", env_logger = "0.11"
// Escolha o nível ao rodar:  RUST_LOG=debug cargo run   (no PowerShell: $env:RUST_LOG="debug")
use log::{debug, error, info, trace, warn};

fn dividir(a: f64, b: f64) -> Option<f64> {
    trace!("dividir({a}, {b})");
    if b == 0.0 {
        warn!("divisão por zero pedida");
        return None;
    }
    Some(a / b)
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .init();

    info!("programa iniciado");
    debug!("só aparece com RUST_LOG=debug");
    match dividir(10.0, 0.0) {
        Some(r) => info!("resultado {r}"),
        None => error!("não foi possível dividir"),
    }
    if let Some(r) = dividir(9.0, 3.0) {
        info!("9 / 3 = {r}");
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"env_logger = "0.11""#),
        docs_url: "https://docs.rs/env_logger/latest/env_logger/",
    },

    // ─── AMPLIAÇÃO 01/12/2026: std essencial, texto, traits, segurança, dados e interfaces ───
    RustLibItem {
        id: "std_string",
        name: "String e &str (std::string)",
        category: LibCategory::Text,
        summary: "Texto em UTF-8: String é dono e cresce; &str é um empréstimo de um pedaço de texto.",
        description: "`String` guarda texto UTF-8 na heap e pode crescer; `&str` é uma fatia (emprestada) de texto, como os literais \"assim\".\nComo cada caractere pode ocupar de 1 a 4 bytes, o Rust não deixa indexar `s[0]`: use `.chars()`, `.char_indices()` ou fatias por limites válidos.\nPrefira receber `&str` nos parâmetros (aceita String e literais) e devolver `String` quando criar texto novo.",
        key_types: &["String", "&str", "Chars", "char_indices"],
        key_methods: &[".push_str(&str)", ".split(pat) / .split_whitespace()", ".trim()", ".replace(de, para)", ".to_uppercase()", ".chars().rev()", ".find(pat) -> Option<usize>", "format!(..)"],
        example_code: r#"fn contar_vogais(texto: &str) -> usize {
    texto.chars().filter(|c| "aeiouáéíóúãõâêô".contains(c.to_ascii_lowercase())).count()
}

fn iniciais(nome: &str) -> String {
    nome.split_whitespace().filter_map(|p| p.chars().next()).map(|c| c.to_ascii_uppercase()).collect()
}

fn main() {
    let mut s = String::from("Olá");
    s.push_str(", mundo");
    s.push('!');
    println!("{s} — {} bytes, {} caracteres", s.len(), s.chars().count());

    let frase = "  Rust é rápido, seguro e produtivo  ";
    let limpa = frase.trim();
    println!("palavras: {:?}", limpa.split(", ").collect::<Vec<_>>());
    println!("vogais: {}", contar_vogais(limpa));
    println!("invertida: {}", limpa.chars().rev().collect::<String>());
    println!("trocada: {}", limpa.replace("rápido", "veloz"));

    if let Some(pos) = limpa.find("seguro") {
        println!("'seguro' começa no byte {pos}: {}", &limpa[pos..]);
    }
    println!("iniciais: {}", iniciais("fabricio riva da silva"));

    // Converter número <-> texto
    let n: i32 = "42".parse().unwrap();
    let t = (n * 2).to_string();
    println!("{t:>8}|{t:<8}|{t:^8}|");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/string/struct.String.html",
    },
    RustLibItem {
        id: "std_fmt",
        name: "std::fmt (formatação e Display)",
        category: LibCategory::Text,
        summary: "Como o println!/format! formatam valores: alinhamento, casas decimais, Debug e Display próprios.",
        description: "As macros `format!`, `println!`, `write!` usam a mini-linguagem de `std::fmt`: `{}` chama `Display`, `{:?}` chama `Debug`, `{:#?}` imprime bonito.\nDentro das chaves dá para controlar largura, alinhamento, preenchimento, sinal, casas decimais e base numérica.\nImplemente `fmt::Display` nos seus tipos para que apareçam bem para o usuário.",
        key_types: &["fmt::Display", "fmt::Debug", "fmt::Formatter", "fmt::Result"],
        key_methods: &["impl fmt::Display for T", "write!(f, ..)", "{:>10} / {:<10} / {:^10}", "{:08.3}", "{:x} {:b} {:o} {:e}", "{:#?}"],
        example_code: r#"use std::fmt;

struct Dinheiro(i64); // centavos

impl fmt::Display for Dinheiro {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (reais, cent) = (self.0 / 100, (self.0 % 100).abs());
        write!(f, "R$ {reais},{cent:02}")
    }
}

#[derive(Debug)]
struct Produto {
    nome: String,
    preco: Dinheiro,
}

impl fmt::Debug for Dinheiro {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}¢", self.0)
    }
}

fn main() {
    let pi = std::f64::consts::PI;
    println!("[{pi:.2}] [{pi:10.4}] [{pi:<10.1}] [{pi:^10.3}] [{pi:+.1e}]");
    println!("255 = {0:x} = {0:#X} = {0:b} = {0:o} = {0:08b}", 255);
    println!("[{:*^20}]", " RRS ");

    let p = Produto { nome: "Teclado".into(), preco: Dinheiro(19990) };
    println!("{} custa {}", p.nome, p.preco);
    println!("{p:?}");
    println!("{p:#?}");

    // Tabela alinhada
    for (item, qtd, preco) in [("Café", 2, 12.5), ("Pão de queijo", 10, 0.75)] {
        println!("{item:<15}|{qtd:>4}|{:>9.2}", qtd as f64 * preco);
    }
    let largura = 12;
    println!("[{:>largura$}]", "dinâmico");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/fmt/index.html",
    },
    RustLibItem {
        id: "std_iter",
        name: "std::iter (iteradores)",
        category: LibCategory::Collections,
        summary: "A trait Iterator e seus adaptadores: map, filter, fold, zip, chain, take_while, windows e companhia.",
        description: "Quase toda coleção em Rust vira um iterador com `.iter()`, `.iter_mut()` ou `.into_iter()`.\nAdaptadores como `map` e `filter` são preguiçosos: nada roda até um consumidor (`collect`, `sum`, `count`, `for`).\nO compilador otimiza cadeias de iteradores tão bem quanto um laço escrito à mão. Você também pode criar os seus implementando `next()`.",
        key_types: &["Iterator", "IntoIterator", "Peekable", "Rev", "Zip", "Chain"],
        key_methods: &[".map(f)", ".filter(p)", ".fold(ini, f)", ".zip(outro)", ".enumerate()", ".take(n) / .skip(n)", ".flat_map(f)", ".collect::<Vec<_>>()", ".any / .all / .position", ".max_by_key(f)"],
        example_code: r#"/// Iterador próprio: sequência de Collatz
struct Collatz(u64);

impl Iterator for Collatz {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        if self.0 == 1 {
            return None;
        }
        self.0 = if self.0 % 2 == 0 { self.0 / 2 } else { 3 * self.0 + 1 };
        Some(self.0)
    }
}

fn main() {
    let notas = [7.5, 9.0, 4.0, 8.5, 6.0];

    let aprovados = notas.iter().filter(|n| **n >= 6.0).count();
    let media = notas.iter().sum::<f64>() / notas.len() as f64;
    let (pos, maior) = notas.iter().enumerate().fold((0, f64::MIN), |acc, (i, n)| if *n > acc.1 { (i, *n) } else { acc });
    println!("aprovados: {aprovados}, média: {media:.2}, maior: {maior} (posição {pos})");

    let nomes = ["Ana", "Bruno", "Carla"];
    let idades = [31, 25, 28];
    let pares: Vec<String> = nomes.iter().zip(idades).map(|(n, i)| format!("{n}:{i}")).collect();
    println!("{pares:?}");

    let pares_ao_quadrado: Vec<u32> = (1..=20).filter(|n| n % 2 == 0).map(|n| n * n).take_while(|n| *n < 200).collect();
    println!("{pares_ao_quadrado:?}");

    let passos: Vec<u64> = Collatz(27).collect();
    println!("Collatz(27): {} passos, pico {}", passos.len(), passos.iter().max().unwrap());

    let palavras = ["rust", "é", "muito", "legal"];
    let mais_longa = palavras.iter().max_by_key(|p| p.chars().count()).unwrap();
    let letras: String = palavras.iter().flat_map(|p| p.chars().take(1)).collect();
    println!("mais longa: {mais_longa}, iniciais: {letras}");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/iter/trait.Iterator.html",
    },
    RustLibItem {
        id: "std_option_result",
        name: "Option e Result (std::option, std::result)",
        category: LibCategory::Traits,
        summary: "Valores que podem faltar (Option) e operações que podem falhar (Result), sem null e sem exceções.",
        description: "`Option<T>` é `Some(valor)` ou `None`; `Result<T, E>` é `Ok(valor)` ou `Err(erro)`. O compilador obriga a tratar os dois casos.\nO operador `?` devolve o erro (ou o None) para quem chamou, deixando o caminho feliz limpo.\nCombinadores como `map`, `and_then`, `unwrap_or`, `ok_or` e `filter` evitam `match` aninhados. Use `unwrap()` só em protótipos e testes.",
        key_types: &["Option<T>", "Result<T, E>", "Some / None", "Ok / Err"],
        key_methods: &["? (operador)", ".map(f)", ".and_then(f)", ".unwrap_or(padrão)", ".unwrap_or_else(f)", ".ok_or(erro)", ".ok()", "if let Some(x) = ..", "let Some(x) = .. else { .. }"],
        example_code: r#"use std::collections::HashMap;

fn dividir(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 { Err("divisão por zero".into()) } else { Ok(a / b) }
}

fn idade_de(pessoas: &HashMap<&str, &str>, nome: &str) -> Result<u32, String> {
    let texto = pessoas.get(nome).ok_or(format!("{nome} não cadastrado"))?;
    texto.parse::<u32>().map_err(|e| format!("idade inválida de {nome}: {e}"))
}

fn primeira_palavra_grande(texto: &str) -> Option<&str> {
    texto.split_whitespace().find(|p| p.len() > 5)
}

fn main() {
    let pessoas = HashMap::from([("ana", "31"), ("bia", "vinte")]);
    for n in ["ana", "bia", "caio"] {
        match idade_de(&pessoas, n) {
            Ok(i) => println!("{n}: {i} anos"),
            Err(e) => println!("erro: {e}"),
        }
    }

    let resultado = dividir(10.0, 4.0).map(|v| v * 100.0).unwrap_or(0.0);
    println!("10/4 em %: {resultado}");
    println!("10/0: {:?}", dividir(10.0, 0.0));

    let tamanho = primeira_palavra_grande("um texto qualquer aqui").map(str::len).unwrap_or(0);
    println!("tamanho da palavra grande: {tamanho}");

    // let-else: sai cedo quando não há valor
    let Some(p) = primeira_palavra_grande("oi tudo bem") else {
        println!("nenhuma palavra grande");
        return;
    };
    println!("{p}");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/option/enum.Option.html",
    },
    RustLibItem {
        id: "std_traits_comuns",
        name: "Traits do dia a dia (Clone, Debug, PartialEq, Ord, Default, From)",
        category: LibCategory::Traits,
        summary: "As traits que quase todo tipo implementa, quase sempre com #[derive], e as conversões From/Into.",
        description: "Com `#[derive(...)]` o compilador escreve a implementação para você: `Debug` (imprimir com {:?}), `Clone`/`Copy` (copiar), `PartialEq`/`Eq` (==), `PartialOrd`/`Ord` (ordenar), `Hash` (chave de HashMap) e `Default` (valor padrão).\n`From`/`Into` padronizam conversões entre tipos; implementando `From<A> for B` você ganha `a.into()` de graça.\n`AsRef`, `Deref` e `Display` completam o kit de traits mais usadas.",
        key_types: &["Clone", "Copy", "Debug", "PartialEq / Eq", "PartialOrd / Ord", "Hash", "Default", "From / Into"],
        key_methods: &["#[derive(Debug, Clone, PartialEq)]", "impl From<A> for B", ".into()", ".clone()", "Default::default()", "..Default::default()", ".cmp(&b)"],
        example_code: r#"use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Naipe {
    Paus,
    Ouros,
    Copas,
    Espadas,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Carta {
    valor: u8,
    naipe: Naipe,
}

#[derive(Debug, Default)]
struct Config {
    volume: u8,
    tela_cheia: bool,
    nome: String,
}

struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let mut mao = vec![
        Carta { valor: 12, naipe: Naipe::Copas },
        Carta { valor: 3, naipe: Naipe::Espadas },
        Carta { valor: 12, naipe: Naipe::Paus },
    ];
    mao.sort(); // usa Ord derivado: primeiro valor, depois naipe
    println!("{mao:?}");
    let unicas: HashSet<Carta> = mao.iter().cloned().collect();
    println!("{} cartas diferentes; iguais? {}", unicas.len(), mao[0] == mao[0].clone());

    let cfg = Config { volume: 80, ..Default::default() };
    println!("{cfg:?}");

    let f: Fahrenheit = Celsius(37.0).into();
    println!("37 °C = {:.1} °F", f.0);
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/index.html#traits",
    },
    RustLibItem {
        id: "std_generics",
        name: "Genéricos e lifetimes",
        category: LibCategory::Traits,
        summary: "Código que funciona para vários tipos (com limites de trait) e a anotação de tempo de vida das referências.",
        description: "Funções e structs genéricas (`fn maior<T: PartialOrd>(..)`) são compiladas uma vez para cada tipo usado: zero custo em tempo de execução.\nLimites de trait (`T: Display + Clone`, ou `where`) dizem o que o tipo precisa saber fazer. `impl Trait` simplifica parâmetros e retornos.\nLifetimes (`'a`) ligam a validade de referências: dizem ao compilador que o retorno vive tanto quanto a entrada.",
        key_types: &["<T>", "where T: Trait", "impl Trait", "'a", "PhantomData"],
        key_methods: &["fn f<T: Ord>(x: &[T]) -> &T", "struct Pilha<T> { .. }", "impl<T> Pilha<T>", "fn f<'a>(x: &'a str) -> &'a str", "fn g(x: impl Display)"],
        example_code: r#"use std::fmt::Display;

fn maior<T: PartialOrd>(lista: &[T]) -> Option<&T> {
    let mut m = lista.first()?;
    for item in lista {
        if item > m {
            m = item;
        }
    }
    Some(m)
}

#[derive(Debug)]
struct Pilha<T> {
    itens: Vec<T>,
}

impl<T: Display> Pilha<T> {
    fn new() -> Self {
        Pilha { itens: Vec::new() }
    }
    fn empilhar(&mut self, v: T) {
        self.itens.push(v);
    }
    fn desempilhar(&mut self) -> Option<T> {
        self.itens.pop()
    }
    fn topo(&self) -> Option<&T> {
        self.itens.last()
    }
}

// O retorno vive tanto quanto a menor das duas entradas
fn mais_longa<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn anunciar(item: impl Display) -> String {
    format!("*** {item} ***")
}

fn main() {
    println!("{:?} {:?} {:?}", maior(&[3, 9, 2]), maior(&[1.5, 0.2]), maior(&["pera", "uva"]));
    println!("{:?}", maior::<i32>(&[]));

    let mut p = Pilha::new();
    for palavra in ["um", "dois", "três"] {
        p.empilhar(palavra);
    }
    println!("topo: {:?}, tirado: {:?}, resto: {:?}", p.topo(), p.desempilhar(), p);

    let a = String::from("ownership");
    let resultado = mais_longa(&a, "borrow");
    println!("{}", anunciar(resultado));
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/book/ch10-00-generics.html",
    },
    RustLibItem {
        id: "std_closures",
        name: "Closures (Fn, FnMut, FnOnce)",
        category: LibCategory::Traits,
        summary: "Funções anônimas que capturam variáveis do ambiente, passadas como parâmetro ou guardadas em structs.",
        description: "Uma closure `|x| x + 1` pode ler (`Fn`), alterar (`FnMut`) ou consumir (`FnOnce`) as variáveis que captura. O compilador escolhe sozinho.\n`move` faz a closure levar a posse das variáveis, essencial para mandar para outra thread.\nPara guardar closures diferentes numa lista use `Box<dyn Fn(..)>`; para receber uma, `impl Fn(..)` ou um genérico `F: Fn(..)`.",
        key_types: &["Fn", "FnMut", "FnOnce", "Box<dyn Fn(T) -> U>", "impl Fn"],
        key_methods: &["|x| x * 2", "move || ..", "fn aplicar<F: Fn(i32) -> i32>(f: F)", "-> impl Fn(i32) -> i32", "vec![Box::new(|x| ..)]"],
        example_code: r#"fn aplicar_duas_vezes<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

fn somador(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n // `n` é levado para dentro da closure
}

fn main() {
    let dobro = |x| x * 2;
    println!("{}", aplicar_duas_vezes(dobro, 5)); // 20

    let mais_dez = somador(10);
    println!("{}", mais_dez(1));

    // FnMut: altera uma variável capturada
    let mut contador = 0;
    let mut contar = || {
        contador += 1;
        contador
    };
    contar();
    contar();
    println!("contou {} vezes", contar());

    // FnOnce: consome o que capturou
    let nome = String::from("Fabricio");
    let despedir = move || format!("tchau, {nome}");
    println!("{}", despedir());

    // Lista de operações diferentes
    let operacoes: Vec<(&str, Box<dyn Fn(f64) -> f64>)> = vec![
        ("raiz", Box::new(f64::sqrt)),
        ("quadrado", Box::new(|x| x * x)),
        ("metade", Box::new(|x| x / 2.0)),
    ];
    for (nome, op) in &operacoes {
        println!("{nome}(16) = {}", op(16.0));
    }

    let mut v = vec![5, 3, 8, 1];
    v.sort_by(|a, b| b.cmp(a)); // closure como critério de ordenação
    println!("{v:?}");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/book/ch13-01-closures.html",
    },
    RustLibItem {
        id: "std_rc",
        name: "std::rc::Rc e Weak",
        category: LibCategory::MemoryTypes,
        summary: "Vários donos do mesmo valor numa só thread (contagem de referências), com Weak para evitar ciclos.",
        description: "`Rc<T>` permite que vários pedaços do programa compartilhem o mesmo dado; ele é liberado quando o último `Rc` some.\nCombine com `RefCell<T>` para poder alterar o valor compartilhado (as regras de empréstimo passam a ser conferidas em tempo de execução).\n`Weak<T>` aponta sem ser dono: ideal para referências \"para cima\" (filho → pai) sem criar ciclos que vazam memória. Para várias threads use `Arc`.",
        key_types: &["Rc<T>", "Weak<T>", "RefCell<T>", "Rc<RefCell<T>>"],
        key_methods: &["Rc::new(v)", "Rc::clone(&rc)", "Rc::strong_count(&rc)", "Rc::downgrade(&rc)", "weak.upgrade() -> Option<Rc<T>>", ".borrow() / .borrow_mut()"],
        example_code: r#"use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Pasta {
    nome: String,
    pai: RefCell<Weak<Pasta>>,
    filhas: RefCell<Vec<Rc<Pasta>>>,
}

impl Pasta {
    fn nova(nome: &str) -> Rc<Pasta> {
        Rc::new(Pasta { nome: nome.into(), pai: RefCell::new(Weak::new()), filhas: RefCell::new(vec![]) })
    }
    fn adicionar(pai: &Rc<Pasta>, filha: Rc<Pasta>) {
        *filha.pai.borrow_mut() = Rc::downgrade(pai);
        pai.filhas.borrow_mut().push(filha);
    }
    fn caminho(&self) -> String {
        match self.pai.borrow().upgrade() {
            Some(p) => format!("{}/{}", p.caminho(), self.nome),
            None => self.nome.clone(),
        }
    }
}

fn main() {
    let raiz = Pasta::nova("C:");
    let projetos = Pasta::nova("Projetos");
    let rrs = Pasta::nova("RRS");
    Pasta::adicionar(&raiz, Rc::clone(&projetos));
    Pasta::adicionar(&projetos, Rc::clone(&rrs));
    println!("{}", rrs.caminho());
    println!("donos de 'Projetos': {} (Weak: {})", Rc::strong_count(&projetos), Rc::weak_count(&projetos));

    // Lista compartilhada e alterável
    let historico = Rc::new(RefCell::new(Vec::<String>::new()));
    let editor = Rc::clone(&historico);
    editor.borrow_mut().push("abriu main.rs".into());
    historico.borrow_mut().push("salvou".into());
    println!("{:?}", historico.borrow());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/rc/struct.Rc.html",
    },
    RustLibItem {
        id: "std_borrow_cow",
        name: "std::borrow::Cow",
        category: LibCategory::MemoryTypes,
        summary: "\"Clone on write\": empresta quando dá e só copia quando precisa mudar o dado.",
        description: "`Cow<'a, str>` pode ser `Borrowed(&str)` ou `Owned(String)`. Funções que às vezes precisam alterar o texto e às vezes não devolvem `Cow` e evitam alocações desnecessárias.\n`.to_mut()` transforma em dono só na hora de alterar; `.into_owned()` entrega o valor próprio.\nMuito usado em parsers, normalização de texto e APIs como `String::from_utf8_lossy`.",
        key_types: &["Cow<'a, B>", "Cow::Borrowed", "Cow::Owned", "ToOwned"],
        key_methods: &["Cow::Borrowed(x)", "Cow::Owned(y)", ".to_mut()", ".into_owned()", "matches!(c, Cow::Borrowed(_))"],
        example_code: r#"use std::borrow::Cow;

/// Só aloca uma String nova se houver espaço para trocar
fn sem_espacos(texto: &str) -> Cow<'_, str> {
    if texto.contains(' ') {
        Cow::Owned(texto.replace(' ', "_"))
    } else {
        Cow::Borrowed(texto)
    }
}

fn normalizar_nome(nome: &str) -> Cow<'_, str> {
    let mut c = Cow::Borrowed(nome.trim());
    if c.chars().next().is_some_and(|l| l.is_lowercase()) {
        let mut letras = c.chars();
        let primeira = letras.next().unwrap().to_uppercase().collect::<String>();
        c = Cow::Owned(primeira + letras.as_str());
    }
    c
}

fn main() {
    for t in ["arquivo.rs", "meu arquivo novo.rs"] {
        let r = sem_espacos(t);
        let tipo = if matches!(r, Cow::Borrowed(_)) { "emprestado" } else { "copiado" };
        println!("{t:?} → {r:?} ({tipo})");
    }
    println!("{}", normalizar_nome("  fabricio "));
    println!("{}", normalizar_nome("Rust"));

    let bytes = b"ol\xC3\xA1 \xFF";
    let texto = String::from_utf8_lossy(bytes); // Cow: só copia porque há byte inválido
    println!("{texto}");

    let mut c: Cow<[i32]> = Cow::Borrowed(&[1, 2, 3]);
    c.to_mut().push(4); // copia aqui
    println!("{c:?}");
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/borrow/enum.Cow.html",
    },
    RustLibItem {
        id: "std_ops",
        name: "std::ops (sobrecarga de operadores)",
        category: LibCategory::Traits,
        summary: "Faça +, -, *, [], += e - unário funcionarem com seus tipos implementando Add, Mul, Index...",
        description: "Cada operador é uma trait: `a + b` chama `Add::add(a, b)`, `v[i]` chama `Index::index`, `a += b` chama `AddAssign`.\nImplementar essas traits deixa tipos matemáticos (vetores, frações, dinheiro) naturais de usar.\n`Deref`, `Drop`, `Range` e `Fn` também moram em `std::ops`.",
        key_types: &["Add", "Sub", "Mul", "Neg", "Index / IndexMut", "AddAssign", "Range", "Deref", "Drop"],
        key_methods: &["impl Add for T { type Output = T; fn add(..) }", "impl Index<usize> for T", "impl Neg for T", "impl AddAssign for T"],
        example_code: r#"use std::ops::{Add, AddAssign, Index, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vetor {
    x: f64,
    y: f64,
}

impl Add for Vetor {
    type Output = Vetor;
    fn add(self, o: Vetor) -> Vetor {
        Vetor { x: self.x + o.x, y: self.y + o.y }
    }
}
impl Sub for Vetor {
    type Output = Vetor;
    fn sub(self, o: Vetor) -> Vetor {
        Vetor { x: self.x - o.x, y: self.y - o.y }
    }
}
impl Mul<f64> for Vetor {
    type Output = Vetor;
    fn mul(self, k: f64) -> Vetor {
        Vetor { x: self.x * k, y: self.y * k }
    }
}
impl Neg for Vetor {
    type Output = Vetor;
    fn neg(self) -> Vetor {
        Vetor { x: -self.x, y: -self.y }
    }
}
impl AddAssign for Vetor {
    fn add_assign(&mut self, o: Vetor) {
        self.x += o.x;
        self.y += o.y;
    }
}

struct Polinomio(Vec<f64>);

impl Index<usize> for Polinomio {
    type Output = f64;
    fn index(&self, grau: usize) -> &f64 {
        self.0.get(grau).unwrap_or(&0.0)
    }
}

impl Drop for Polinomio {
    fn drop(&mut self) {
        println!("(polinômio de grau {} liberado)", self.0.len().saturating_sub(1));
    }
}

fn main() {
    let mut posicao = Vetor { x: 0.0, y: 0.0 };
    let velocidade = Vetor { x: 1.5, y: -0.5 };
    for _ in 0..4 {
        posicao += velocidade * 2.0;
    }
    println!("posição: {posicao:?}, oposto: {:?}", -posicao);
    println!("diferença: {:?}", posicao - velocidade);

    let p = Polinomio(vec![1.0, 0.0, 3.0]); // 1 + 3x²
    println!("coeficiente de x²: {}, de x⁵: {}", p[2], p[5]);
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/ops/index.html",
    },
    RustLibItem {
        id: "std_error",
        name: "std::error::Error (erros próprios)",
        category: LibCategory::Traits,
        summary: "Como criar tipos de erro próprios, encadear a causa e usar Box<dyn Error> com o operador ?.",
        description: "Um erro em Rust é qualquer tipo que implementa `Debug + Display + Error`. Com `source()` você liga o erro à causa original.\n`Box<dyn Error>` aceita qualquer erro: ótimo para `main` e protótipos. Em bibliotecas, prefira um `enum` com as variações possíveis (o crate `thiserror` gera o código repetitivo).\n`From` permite que o `?` converta erros de bibliotecas no seu tipo automaticamente.",
        key_types: &["dyn Error", "Box<dyn Error>", "Error::source()", "From<E>"],
        key_methods: &["impl std::error::Error for MeuErro", "fn source(&self) -> Option<&(dyn Error + 'static)>", "Result<T, Box<dyn Error>>", "e.to_string()"],
        example_code: r#"use std::error::Error;
use std::fmt;

#[derive(Debug)]
enum ErroImportacao {
    Linha { numero: usize, causa: std::num::ParseFloatError },
    Vazio,
}

impl fmt::Display for ErroImportacao {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErroImportacao::Linha { numero, .. } => write!(f, "valor inválido na linha {numero}"),
            ErroImportacao::Vazio => write!(f, "arquivo vazio"),
        }
    }
}

impl Error for ErroImportacao {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErroImportacao::Linha { causa, .. } => Some(causa),
            ErroImportacao::Vazio => None,
        }
    }
}

fn importar(texto: &str) -> Result<Vec<f64>, ErroImportacao> {
    if texto.trim().is_empty() {
        return Err(ErroImportacao::Vazio);
    }
    texto
        .lines()
        .enumerate()
        .map(|(i, l)| l.trim().parse().map_err(|causa| ErroImportacao::Linha { numero: i + 1, causa }))
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{:?}", importar("1.5\n2\n3.25")?);
    for entrada in ["", "4\nquatro"] {
        if let Err(e) = importar(entrada) {
            print!("erro: {e}");
            if let Some(causa) = e.source() {
                print!(" (causa: {causa})");
            }
            println!();
        }
    }
    Ok(())
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/error/trait.Error.html",
    },
    RustLibItem {
        id: "std_thread",
        name: "std::thread (threads e escopos)",
        category: LibCategory::SyncConcurrency,
        summary: "Criar threads, esperar o resultado com join, threads com escopo que pegam variáveis emprestadas e nomes de thread.",
        description: "`thread::spawn` cria uma thread do sistema operacional e devolve um `JoinHandle` para pegar o resultado.\n`thread::scope` (desde o Rust 1.63) permite que as threads usem referências da pilha, porque o escopo só termina depois de todas.\n`available_parallelism()` diz quantos núcleos usar e `Builder` dá nome e tamanho de pilha às threads.",
        key_types: &["JoinHandle<T>", "Scope", "Builder", "Thread"],
        key_methods: &["thread::spawn(move || ..)", "handle.join()", "thread::scope(|s| s.spawn(..))", "thread::sleep(d)", "thread::available_parallelism()", "Builder::new().name(..)"],
        example_code: r#"use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let nucleos = thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    println!("{nucleos} núcleos disponíveis");

    // spawn + join devolvendo valor
    let tarefa = thread::spawn(|| (1..=1_000_000u64).sum::<u64>());
    println!("soma: {}", tarefa.join().unwrap());

    // scope: as threads leem `dados` emprestado, sem Arc
    let dados: Vec<u64> = (1..=8_000_000).collect();
    let inicio = Instant::now();
    let total: u64 = thread::scope(|s| {
        let pedacos = dados.chunks(dados.len() / nucleos + 1);
        let alcas: Vec<_> = pedacos.map(|p| s.spawn(move || p.iter().map(|x| x % 7).sum::<u64>())).collect();
        alcas.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("total {total} em {:?} com {nucleos} threads", inicio.elapsed());

    // Thread com nome (aparece em mensagens de pânico e em depuradores)
    let h = thread::Builder::new()
        .name("trabalhador-1".into())
        .spawn(|| {
            thread::sleep(Duration::from_millis(50));
            format!("oi da thread {}", thread::current().name().unwrap())
        })
        .unwrap();
    println!("{}", h.join().unwrap());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/thread/index.html",
    },
    RustLibItem {
        id: "std_sync_condvar_barrier",
        name: "Condvar e Barrier (std::sync)",
        category: LibCategory::SyncConcurrency,
        summary: "Fazer threads esperarem um aviso (Condvar) ou se encontrarem num ponto antes de continuar (Barrier).",
        description: "`Condvar` acompanha um `Mutex`: uma thread dorme em `wait_while` até outra mudar o estado e chamar `notify_one`/`notify_all`. Não gasta CPU esperando.\n`Barrier::new(n)` faz `n` threads pararem em `wait()` até todas chegarem; útil em simulações por etapas.\nPara filas de trabalho simples, canais (`mpsc`) costumam ser mais fáceis.",
        key_types: &["Condvar", "Barrier", "Mutex<T>", "Arc<(Mutex<T>, Condvar)>"],
        key_methods: &["cvar.wait_while(guard, cond)", "cvar.notify_one() / notify_all()", "cvar.wait_timeout(g, d)", "Barrier::new(n)", "barrier.wait()"],
        example_code: r#"use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // Condvar: a principal espera a "carga" ficar pronta
    let par = Arc::new((Mutex::new(false), Condvar::new()));
    let par2 = Arc::clone(&par);
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(100)); // simula carregamento
        let (trava, cvar) = &*par2;
        *trava.lock().unwrap() = true;
        cvar.notify_one();
    });
    let (trava, cvar) = &*par;
    let _pronto = cvar.wait_while(trava.lock().unwrap(), |pronto| !*pronto).unwrap();
    println!("carga pronta, seguindo");

    // Barrier: 4 corredores esperam todos chegarem a cada etapa
    let n = 4;
    let barreira = Arc::new(Barrier::new(n));
    let alcas: Vec<_> = (0..n)
        .map(|id| {
            let b = Arc::clone(&barreira);
            thread::spawn(move || {
                for etapa in 1..=3 {
                    thread::sleep(Duration::from_millis(10 * (id as u64 + 1)));
                    let r = b.wait();
                    if r.is_leader() {
                        println!("todos terminaram a etapa {etapa}");
                    }
                }
            })
        })
        .collect();
    for a in alcas {
        a.join().unwrap();
    }
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/sync/struct.Condvar.html",
    },
    RustLibItem {
        id: "std_char",
        name: "char e Unicode",
        category: LibCategory::Text,
        summary: "O tipo char (um ponto de código Unicode de 4 bytes): classificar, converter e percorrer letras com acento e emojis.",
        description: "Em Rust um `char` é qualquer caractere Unicode ('a', 'ç', 'λ', '🦀') e sempre ocupa 4 bytes; dentro de uma `String` ele usa de 1 a 4 bytes (UTF-8).\nMétodos como `is_alphabetic`, `is_numeric`, `to_digit`, `to_uppercase` funcionam com qualquer idioma.\nPara \"letras como o usuário vê\" (emoji com tom de pele, acento combinado), use o crate `unicode-segmentation`.",
        key_types: &["char", "u32 (código)", "ToUppercase", "EscapeUnicode"],
        key_methods: &["c.is_alphabetic()", "c.is_numeric()", "c.to_digit(10)", "c.to_uppercase()", "c as u32", "char::from_u32(n)", "c.len_utf8()", "char::from_digit(d, 16)"],
        example_code: r#"fn cifra_de_cesar(texto: &str, desloc: u8) -> String {
    texto
        .chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + desloc) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + desloc) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

fn main() {
    for c in ['R', 'ç', '7', ' ', 'λ', '🦀'] {
        println!(
            "{c:?}: letra={} número={} maiúscula={:?} código=U+{:04X} bytes={}",
            c.is_alphabetic(),
            c.is_numeric(),
            c.to_uppercase().to_string(),
            c as u32,
            c.len_utf8()
        );
    }

    let digitos: u32 = "a1b2c3".chars().filter_map(|c| c.to_digit(10)).sum();
    println!("soma dos dígitos: {digitos}");
    println!("hex de 11: {:?}", char::from_digit(11, 16));
    println!("U+1F980 = {:?}", char::from_u32(0x1F980));

    let segredo = cifra_de_cesar("Rust e Seguro", 3);
    println!("{segredo} → {}", cifra_de_cesar(&segredo, 23));

    let palavra = "Ação";
    println!("{palavra}: {} bytes, {} chars", palavra.len(), palavra.chars().count());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/primitive.char.html",
    },
    RustLibItem {
        id: "std_slice_array",
        name: "Arrays, slices e Vec (fatias)",
        category: LibCategory::Collections,
        summary: "Arrays de tamanho fixo, Vec que cresce e as fatias &[T] que os dois emprestam, com ordenação, busca e janelas.",
        description: "`[T; N]` tem tamanho fixo na pilha; `Vec<T>` cresce na heap; `&[T]` é uma visão emprestada de um pedaço de qualquer um dos dois.\nFatias têm dezenas de métodos prontos: `sort`, `binary_search`, `chunks`, `windows`, `split_at`, `contains`, `iter().rev()`, `rotate_left`, `dedup`.\nEscreva funções que recebem `&[T]` em vez de `&Vec<T>`: assim aceitam arrays, vetores e pedaços deles.",
        key_types: &["[T; N]", "Vec<T>", "&[T]", "&mut [T]", "Chunks", "Windows"],
        key_methods: &[".sort() / .sort_unstable_by_key(f)", ".binary_search(&x)", ".chunks(n)", ".windows(n)", ".split_at(i)", ".contains(&x)", ".dedup()", ".retain(p)", ".rotate_left(n)"],
        example_code: r#"fn media(valores: &[f64]) -> f64 {
    if valores.is_empty() { 0.0 } else { valores.iter().sum::<f64>() / valores.len() as f64 }
}

fn main() {
    let temperaturas = [22.5, 24.0, 19.5, 30.1, 27.3, 18.0, 25.5]; // array de 7
    println!("média da semana: {:.1}", media(&temperaturas));
    println!("média do fim de semana: {:.1}", media(&temperaturas[5..])); // fatia

    // Médias móveis de 3 dias
    let moveis: Vec<String> = temperaturas.windows(3).map(|j| format!("{:.1}", media(j))).collect();
    println!("móveis: {moveis:?}");

    let mut v = vec![5, 3, 8, 3, 1, 8, 9];
    v.sort();
    v.dedup();
    println!("ordenado sem repetição: {v:?}");
    println!("8 está em {:?}; 4 entraria em {:?}", v.binary_search(&8), v.binary_search(&4));

    v.retain(|x| x % 2 == 1);
    v.rotate_left(1);
    println!("ímpares girados: {v:?}");

    for (i, bloco) in (1..=10).collect::<Vec<_>>().chunks(4).enumerate() {
        println!("lote {i}: {bloco:?}");
    }

    let (esq, dir) = temperaturas.split_at(3);
    println!("{} + {} itens", esq.len(), dir.len());
    let matriz = [[1, 2, 3], [4, 5, 6]];
    println!("matriz[1][2] = {}", matriz[1][2]);
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/primitive.slice.html",
    },
    RustLibItem {
        id: "std_num",
        name: "Números inteiros (checked, wrapping, saturating)",
        category: LibCategory::MemoryTypes,
        summary: "Tipos numéricos, limites, conversões seguras e as três formas de lidar com estouro (overflow).",
        description: "Rust tem inteiros de tamanho explícito (`i8`..`i128`, `u8`..`u128`, `isize`/`usize`) e `f32`/`f64`.\nEm modo debug, estouro causa pânico; em release, dá a volta. Para ter controle use `checked_*` (devolve `Option`), `wrapping_*` (dá a volta) ou `saturating_*` (para no limite).\nConversões com `as` podem cortar valores; prefira `TryFrom`/`try_into()` quando o valor pode não caber.",
        key_types: &["i32 / u64 / usize / f64", "NonZeroU32", "TryFrom", "Wrapping<T>"],
        key_methods: &[".checked_add(x) -> Option", ".wrapping_mul(x)", ".saturating_sub(x)", ".pow(n)", "u8::try_from(x)", "i32::MAX", ".count_ones()", ".leading_zeros()", ".abs_diff(x)"],
        example_code: r#"use std::convert::TryFrom;

fn fatorial(n: u64) -> Option<u64> {
    (1..=n).try_fold(1u64, |acc, x| acc.checked_mul(x))
}

fn main() {
    println!("u8: {}..={}, i32: {}..={}", u8::MIN, u8::MAX, i32::MIN, i32::MAX);

    let a: u8 = 250;
    println!("checked:    {:?}", a.checked_add(10)); // None
    println!("wrapping:   {}", a.wrapping_add(10)); // 4
    println!("saturating: {}", a.saturating_add(10)); // 255

    for n in [20, 21] {
        match fatorial(n) {
            Some(f) => println!("{n}! = {f}"),
            None => println!("{n}! não cabe em u64"),
        }
    }

    // Conversão segura
    let grande: i64 = 300;
    match u8::try_from(grande) {
        Ok(v) => println!("cabe: {v}"),
        Err(e) => println!("não cabe em u8: {e}"),
    }
    println!("com `as` (corta): {}", grande as u8);

    let x: u32 = 0b1011_0000;
    println!("{x}: {} bits ligados, {} zeros à esquerda", x.count_ones(), x.leading_zeros());
    println!("distância 3..10 = {}", 3u32.abs_diff(10));
    println!("0.1 + 0.2 == 0.3? {} (use tolerância: {})", 0.1 + 0.2 == 0.3, ((0.1f64 + 0.2) - 0.3).abs() < 1e-12);
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/primitive.i32.html",
    },
    RustLibItem {
        id: "std_any",
        name: "std::any (Any e TypeId)",
        category: LibCategory::Traits,
        summary: "Descobrir o tipo de um valor em tempo de execução e guardar valores de tipos diferentes juntos.",
        description: "`dyn Any` guarda qualquer tipo `'static` e permite tentar convertê-lo de volta com `downcast_ref::<T>()`.\n`TypeId::of::<T>()` identifica tipos de forma única; `type_name::<T>()` devolve o nome (bom para depuração).\nÉ útil em sistemas de plugins, mapas de recursos de motores de jogo e mensagens genéricas, mas na maioria dos casos um `enum` resolve melhor.",
        key_types: &["dyn Any", "Box<dyn Any>", "TypeId", "type_name"],
        key_methods: &["v.downcast_ref::<T>()", "b.downcast::<T>()", "TypeId::of::<T>()", "std::any::type_name::<T>()", "v.is::<T>()"],
        example_code: r#"use std::any::{type_name, Any, TypeId};
use std::collections::HashMap;

/// Guarda um recurso de cada tipo (como o "Resources" de um motor de jogo)
#[derive(Default)]
struct Recursos {
    mapa: HashMap<TypeId, Box<dyn Any>>,
}

impl Recursos {
    fn inserir<T: Any>(&mut self, v: T) {
        self.mapa.insert(TypeId::of::<T>(), Box::new(v));
    }
    fn pegar<T: Any>(&self) -> Option<&T> {
        self.mapa.get(&TypeId::of::<T>())?.downcast_ref::<T>()
    }
}

struct Pontuacao(u32);
struct NomeJogador(String);

fn descrever(v: &dyn Any) -> String {
    if let Some(n) = v.downcast_ref::<i32>() {
        format!("inteiro {n}")
    } else if let Some(s) = v.downcast_ref::<String>() {
        format!("texto {s:?}")
    } else {
        "tipo desconhecido".into()
    }
}

fn main() {
    let mut r = Recursos::default();
    r.inserir(Pontuacao(1500));
    r.inserir(NomeJogador("Fabricio".into()));
    if let (Some(p), Some(n)) = (r.pegar::<Pontuacao>(), r.pegar::<NomeJogador>()) {
        println!("{} tem {} pontos", n.0, p.0);
    }
    println!("{:?}", r.pegar::<f64>().is_none());

    for v in [Box::new(42) as Box<dyn Any>, Box::new(String::from("oi")), Box::new(3.5)] {
        println!("{}", descrever(v.as_ref()));
    }
    println!("{}", type_name::<HashMap<String, Vec<u8>>>());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/any/index.html",
    },
    RustLibItem {
        id: "std_macros",
        name: "Macros declarativas (macro_rules!)",
        category: LibCategory::Traits,
        summary: "Escrever macros próprias que geram código, como vec! e println!, com padrões e repetições.",
        description: "`macro_rules!` compara a entrada com padrões e expande para código Rust antes da compilação.\nFragmentos como `$x:expr`, `$t:ty`, `$nome:ident` e repetições `$( ... ),*` permitem aceitar listas de qualquer tamanho.\nUse macros para eliminar código repetitivo que funções não conseguem (número variável de argumentos, gerar structs, testes em lote).",
        key_types: &["macro_rules!", "$x:expr", "$i:ident", "$t:ty", "$( .. ),*"],
        key_methods: &["macro_rules! nome { (padrão) => { expansão }; }", "#[macro_export]", "$( $x:expr ),* $(,)?", "stringify!($x)", "concat!(..)"],
        example_code: r#"// Cria um HashMap como o vec! cria um Vec
macro_rules! mapa {
    ( $( $chave:expr => $valor:expr ),* $(,)? ) => {{
        let mut m = std::collections::HashMap::new();
        $( m.insert($chave, $valor); )*
        m
    }};
}

// Mostra a expressão e o resultado (como o dbg!, mas mais curto)
macro_rules! mostrar {
    ($e:expr) => {
        println!("{} = {:?}", stringify!($e), $e)
    };
}

// Gera uma struct com getters para cada campo
macro_rules! struct_com_getters {
    ($nome:ident { $( $campo:ident : $tipo:ty ),* }) => {
        struct $nome { $( $campo: $tipo ),* }
        impl $nome {
            $( fn $campo(&self) -> &$tipo { &self.$campo } )*
        }
    };
}

struct_com_getters!(Livro { titulo: String, paginas: u32 });

// Máximo de qualquer número de argumentos (recursão)
macro_rules! maximo {
    ($x:expr) => ($x);
    ($x:expr, $($resto:expr),+) => {{ let r = maximo!($($resto),+); if $x > r { $x } else { r } }};
}

fn main() {
    let capitais = mapa! { "PR" => "Curitiba", "SC" => "Florianópolis", "RS" => "Porto Alegre" };
    mostrar!(capitais.get("PR"));
    mostrar!(2 + 3 * 4);
    mostrar!(maximo!(3, 17, 9, 12));

    let l = Livro { titulo: "O Livro de Rust".into(), paginas: 552 };
    println!("{} tem {} páginas", l.titulo(), l.paginas());
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/book/ch20-05-macros.html",
    },
    RustLibItem {
        id: "std_hash",
        name: "std::hash (Hash e hashers)",
        category: LibCategory::Collections,
        summary: "A trait Hash que permite usar seus tipos como chave de HashMap/HashSet, e como calcular um hash rápido.",
        description: "Para ser chave de `HashMap` o tipo precisa de `Eq + Hash`; quase sempre basta `#[derive(PartialEq, Eq, Hash)]`.\nSe dois valores são iguais (`==`), seus hashes têm de ser iguais: ao implementar `Hash` à mão, use os mesmos campos que o `PartialEq`.\n`DefaultHasher` (SipHash) resiste a ataques; não é criptográfico (para isso use SHA-256 do crate `sha2`).",
        key_types: &["Hash", "Hasher", "DefaultHasher", "BuildHasher"],
        key_methods: &["#[derive(Hash, PartialEq, Eq)]", "impl Hash for T { fn hash<H: Hasher>(&self, s: &mut H) }", "DefaultHasher::new()", "h.finish() -> u64"],
        example_code: r#"use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Ponto {
    x: i32,
    y: i32,
}

/// E-mail que ignora maiúsculas: igualdade e hash precisam concordar
#[derive(Debug, Eq)]
struct Email(String);

impl PartialEq for Email {
    fn eq(&self, o: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&o.0)
    }
}
impl Hash for Email {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.to_ascii_lowercase().hash(h);
    }
}

fn hash_de<T: Hash>(v: &T) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

fn main() {
    let mut visitados: HashSet<Ponto> = HashSet::new();
    let caminho = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 0)];
    for (x, y) in caminho {
        if !visitados.insert(Ponto { x, y }) {
            println!("já passou por ({x}, {y})");
        }
    }

    let mut cadastro: HashMap<Email, &str> = HashMap::new();
    cadastro.insert(Email("Ana@Exemplo.com".into()), "Ana");
    println!("achou? {:?}", cadastro.get(&Email("ana@exemplo.com".into())));

    println!("hash de (1,2): {:016x}", hash_de(&Ponto { x: 1, y: 2 }));
    println!("mesmo hash? {}", hash_de(&"rust") == hash_de(&"rust"));
}
"#,
        is_std: true,
        cargo_dep: None,
        docs_url: "https://doc.rust-lang.org/std/hash/index.html",
    },
    RustLibItem {
        id: "crate_serde_json",
        name: "serde_json",
        category: LibCategory::Ecosystem,
        summary: "JSON em Rust: ler e escrever com structs tipadas (serde) ou com o tipo dinâmico Value e a macro json!.",
        description: "Com `#[derive(Serialize, Deserialize)]` qualquer struct vira JSON e volta com `to_string`/`from_str`.\nQuando o formato é desconhecido ou muda muito, use `serde_json::Value` e acesse campos com `v[\"campo\"]`.\nAtributos como `#[serde(rename_all = \"camelCase\")]`, `default` e `skip_serializing_if` adaptam o formato sem código extra.",
        key_types: &["Value", "Map<String, Value>", "json!", "Error"],
        key_methods: &["serde_json::to_string(&v) / to_string_pretty", "serde_json::from_str::<T>(s)", "json!({ .. })", "v[\"chave\"].as_str()", "from_reader(arquivo)"],
        example_code: r##"// Cargo.toml: serde = { version = "1", features = ["derive"] }, serde_json = "1"
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repositorio {
    nome_completo: String,
    estrelas: u32,
    #[serde(default)]
    topicos: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    licenca: Option<String>,
}

fn main() -> serde_json::Result<()> {
    let texto = r#"{ "nomeCompleto": "rust-lang/rust", "estrelas": 99000, "topicos": ["compiler"] }"#;
    let repo: Repositorio = serde_json::from_str(texto)?;
    println!("{repo:?}");
    println!("{}", serde_json::to_string_pretty(&repo)?);

    // JSON dinâmico
    let resposta: Value = serde_json::from_str(r#"{"dados": {"usuarios": [{"nome": "Ana"}, {"nome": "Bruno"}]}}"#)?;
    if let Some(lista) = resposta["dados"]["usuarios"].as_array() {
        let nomes: Vec<&str> = lista.iter().filter_map(|u| u["nome"].as_str()).collect();
        println!("usuários: {nomes:?}");
    }

    let corpo = json!({ "acao": "instalar", "apps": ["bat", "fd"], "silencioso": true });
    println!("{corpo}");
    Ok(())
}
"##,
        is_std: false,
        cargo_dep: Some(r#"serde_json = "1""#),
        docs_url: "https://docs.rs/serde_json/latest/serde_json/",
    },
    RustLibItem {
        id: "crate_chrono",
        name: "chrono",
        category: LibCategory::Ecosystem,
        summary: "Datas e horas com fuso horário: agora, formatar no padrão brasileiro, somar dias e calcular diferenças.",
        description: "`Local::now()` e `Utc::now()` dão o momento atual; `NaiveDate`/`NaiveDateTime` representam datas sem fuso (como uma data de nascimento).\n`format(\"%d/%m/%Y %H:%M\")` formata e `NaiveDate::parse_from_str` lê texto. `Duration` (ou `TimeDelta`) soma e subtrai intervalos.\nAlternativa mais nova: o crate `jiff`; para só medir tempo de execução, use `std::time::Instant`.",
        key_types: &["DateTime<Utc>", "DateTime<Local>", "NaiveDate", "NaiveDateTime", "TimeDelta", "Weekday"],
        key_methods: &["Local::now()", "Utc::now()", ".format(\"%d/%m/%Y\")", "NaiveDate::from_ymd_opt(a, m, d)", "NaiveDate::parse_from_str(s, fmt)", "data + TimeDelta::days(n)", "(a - b).num_days()", ".weekday()"],
        example_code: r#"// Cargo.toml: chrono = "0.4"
use chrono::{Datelike, Local, NaiveDate, TimeDelta, Utc, Weekday};

fn idade(nascimento: NaiveDate, hoje: NaiveDate) -> i32 {
    let mut anos = hoje.year() - nascimento.year();
    if (hoje.month(), hoje.day()) < (nascimento.month(), nascimento.day()) {
        anos -= 1;
    }
    anos
}

fn main() {
    let agora = Local::now();
    println!("agora: {}", agora.format("%d/%m/%Y %H:%M:%S"));
    println!("UTC:   {}", Utc::now().to_rfc3339());

    let hoje = agora.date_naive();
    let nasc = NaiveDate::parse_from_str("15/03/1998", "%d/%m/%Y").unwrap();
    println!("idade: {} anos", idade(nasc, hoje));

    let prazo = hoje + TimeDelta::days(30);
    println!("prazo de 30 dias: {} ({:?})", prazo.format("%d/%m/%Y"), prazo.weekday());

    let natal = NaiveDate::from_ymd_opt(hoje.year(), 12, 25).unwrap();
    println!("faltam {} dias para o Natal", (natal - hoje).num_days());

    // Próximos 3 dias úteis
    let uteis: Vec<String> = hoje
        .iter_days()
        .skip(1)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .take(3)
        .map(|d| d.format("%a %d/%m").to_string())
        .collect();
    println!("próximos dias úteis: {uteis:?}");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"chrono = "0.4""#),
        docs_url: "https://docs.rs/chrono/latest/chrono/",
    },
    RustLibItem {
        id: "crate_base64",
        name: "base64",
        category: LibCategory::Text,
        summary: "Codificar bytes em texto Base64 (e-mails, JSON, URLs de dados, tokens) e decodificar de volta.",
        description: "Base64 transforma qualquer sequência de bytes em texto ASCII seguro para transmitir. Não é criptografia: qualquer um decodifica.\nA versão 0.22 usa \"engines\": `STANDARD` (com `+/` e `=`), `URL_SAFE_NO_PAD` (para URLs e JWT) e outras.\nImporte a trait `Engine` para ter `.encode()` e `.decode()`.",
        key_types: &["Engine", "general_purpose::STANDARD", "URL_SAFE_NO_PAD", "DecodeError"],
        key_methods: &["STANDARD.encode(bytes)", "STANDARD.decode(texto) -> Result<Vec<u8>>", "URL_SAFE_NO_PAD.encode(..)", "encode_string(.., &mut s)"],
        example_code: r#"// Cargo.toml: base64 = "0.22"
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;

fn main() {
    let texto = "Olá, RRS! 🦀";
    let codificado = STANDARD.encode(texto);
    println!("Base64: {codificado}");

    let volta = STANDARD.decode(&codificado).unwrap();
    println!("de volta: {}", String::from_utf8(volta).unwrap());

    // Variante para URLs (sem + / =), usada em JWT e links
    let id = [0xfbu8, 0xff, 0x01, 0x02];
    println!("padrão: {}  |  URL: {}", STANDARD.encode(id), URL_SAFE_NO_PAD.encode(id));

    // Imagem pequena como "data URL" para HTML
    let png_minusculo = [0x89u8, b'P', b'N', b'G'];
    println!("data:image/png;base64,{}", STANDARD.encode(png_minusculo));

    match STANDARD.decode("isso não é base64!") {
        Ok(_) => println!("ok"),
        Err(e) => println!("erro: {e}"),
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"base64 = "0.22""#),
        docs_url: "https://docs.rs/base64/latest/base64/",
    },
    RustLibItem {
        id: "crate_url",
        name: "url",
        category: LibCategory::Net,
        summary: "Ler, validar e montar endereços web: esquema, domínio, caminho, parâmetros de consulta e âncora.",
        description: "`Url::parse` segue o padrão WHATWG (o mesmo dos navegadores) e rejeita endereços malformados.\nVocê acessa cada parte (`host_str`, `path`, `query_pairs`) e monta URLs novas com `join` e `query_pairs_mut`, com a codificação de caracteres feita automaticamente.\nA RRS usa essa ideia para só abrir links `https://` conferidos.",
        key_types: &["Url", "ParseError", "Host", "form_urlencoded"],
        key_methods: &["Url::parse(s)", "url.scheme() / host_str() / path()", "url.query_pairs()", "url.query_pairs_mut().append_pair(k, v)", "base.join(\"rel\")", "url.set_path(..)"],
        example_code: r#"// Cargo.toml: url = "2"
use url::Url;

fn eh_seguro(endereco: &str) -> bool {
    Url::parse(endereco).map(|u| u.scheme() == "https" && u.host_str().is_some()).unwrap_or(false)
}

fn main() -> Result<(), url::ParseError> {
    let u = Url::parse("https://github.com/search?q=rust+gui&type=repositories#resultados")?;
    println!("esquema: {}, host: {:?}, caminho: {}", u.scheme(), u.host_str(), u.path());
    for (k, v) in u.query_pairs() {
        println!("  {k} = {v}");
    }
    println!("âncora: {:?}", u.fragment());

    // Montar URL com parâmetros (espaços e acentos são codificados)
    let mut busca = Url::parse("https://crates.io/search")?;
    busca.query_pairs_mut().append_pair("q", "interface gráfica").append_pair("sort", "downloads");
    println!("{busca}");

    let base = Url::parse("https://doc.rust-lang.org/std/")?;
    println!("{}", base.join("collections/struct.HashMap.html")?);

    for e in ["https://rust-lang.org", "http://exemplo.com", "javascript:alert(1)", "não é url"] {
        println!("{e:30} seguro? {}", eh_seguro(e));
    }
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"url = "2""#),
        docs_url: "https://docs.rs/url/latest/url/",
    },
    RustLibItem {
        id: "crate_bytes",
        name: "bytes",
        category: LibCategory::Net,
        summary: "Buffers de bytes baratos de clonar e fatiar (base do tokio, hyper e reqwest) para protocolos de rede.",
        description: "`Bytes` é um pedaço de memória com contagem de referências: clonar e fatiar não copia os dados.\n`BytesMut` é o buffer de escrita; `freeze()` transforma em `Bytes`. As traits `Buf` e `BufMut` leem e escrevem inteiros em big/little endian.\nIdeal para montar e interpretar pacotes binários de protocolos.",
        key_types: &["Bytes", "BytesMut", "Buf", "BufMut"],
        key_methods: &["BytesMut::with_capacity(n)", "buf.put_u16(x) / put_slice(..)", "buf.freeze()", "b.slice(a..b)", "b.get_u32()", "b.remaining()", "b.split_to(n)"],
        example_code: r#"// Cargo.toml: bytes = "1"
use bytes::{Buf, BufMut, Bytes, BytesMut};

/// Pacote: [tipo: u8][tamanho: u16][conteúdo]
fn montar(tipo: u8, conteudo: &str) -> Bytes {
    let mut buf = BytesMut::with_capacity(3 + conteudo.len());
    buf.put_u8(tipo);
    buf.put_u16(conteudo.len() as u16);
    buf.put_slice(conteudo.as_bytes());
    buf.freeze()
}

fn ler(mut pacote: Bytes) -> (u8, String) {
    let tipo = pacote.get_u8();
    let tamanho = pacote.get_u16() as usize;
    let corpo = pacote.split_to(tamanho);
    (tipo, String::from_utf8_lossy(&corpo).into_owned())
}

fn main() {
    let p = montar(7, "olá, servidor");
    println!("{} bytes: {:02x?}", p.len(), &p[..6]);

    let copia = p.clone(); // não copia a memória, só a referência
    let cabecalho = p.slice(0..3);
    println!("cabeçalho: {cabecalho:?}");

    let (tipo, texto) = ler(copia);
    println!("tipo {tipo}: {texto}");

    // Vários pacotes no mesmo buffer
    let mut fluxo = BytesMut::new();
    for (t, m) in [(1, "ping"), (2, "dados"), (3, "fim")] {
        fluxo.extend_from_slice(&montar(t, m));
    }
    let mut fluxo = fluxo.freeze();
    while fluxo.has_remaining() {
        let tamanho = 3 + u16::from_be_bytes([fluxo[1], fluxo[2]]) as usize;
        println!("{:?}", ler(fluxo.split_to(tamanho)));
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"bytes = "1""#),
        docs_url: "https://docs.rs/bytes/latest/bytes/",
    },
    RustLibItem {
        id: "crate_flate2",
        name: "flate2 (gzip/deflate)",
        category: LibCategory::FsIo,
        summary: "Comprimir e descomprimir com gzip, zlib e deflate, em memória ou direto de arquivos.",
        description: "O `flate2` oferece codificadores e decodificadores que funcionam como `Write`/`Read`: você escreve dados normais e sai comprimido (ou o contrário).\n`GzEncoder` produz arquivos `.gz` compatíveis com qualquer ferramenta; `Compression::best()` comprime mais, `fast()` vai mais rápido.\nO backend padrão é 100% Rust (miniz_oxide).",
        key_types: &["GzEncoder<W>", "GzDecoder<R>", "ZlibEncoder", "Compression"],
        key_methods: &["GzEncoder::new(saida, Compression::default())", "enc.write_all(..)", "enc.finish()", "GzDecoder::new(entrada).read_to_string(..)", "Compression::best()"],
        example_code: r#"// Cargo.toml: flate2 = "1"
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    let texto = "Rust é rápido. ".repeat(500);

    // Comprimir em memória
    let mut enc = GzEncoder::new(Vec::new(), Compression::best());
    enc.write_all(texto.as_bytes())?;
    let comprimido = enc.finish()?;
    println!("{} bytes → {} bytes ({:.1}%)", texto.len(), comprimido.len(), 100.0 * comprimido.len() as f64 / texto.len() as f64);

    // Descomprimir
    let mut dec = GzDecoder::new(&comprimido[..]);
    let mut volta = String::new();
    dec.read_to_string(&mut volta)?;
    assert_eq!(volta, texto);

    // Gravar um .gz de verdade (abre no 7-Zip, WinRAR etc.)
    let caminho = std::env::temp_dir().join("relatorio.txt.gz");
    let arquivo = std::fs::File::create(&caminho)?;
    let mut gz = GzEncoder::new(arquivo, Compression::default());
    writeln!(gz, "relatório gerado pela RRS")?;
    gz.finish()?;
    println!("salvo em {}", caminho.display());
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"flate2 = "1""#),
        docs_url: "https://docs.rs/flate2/latest/flate2/",
    },
    RustLibItem {
        id: "crate_zip",
        name: "zip",
        category: LibCategory::FsIo,
        summary: "Criar e extrair arquivos .zip, listando o conteúdo e evitando caminhos perigosos (\"zip slip\").",
        description: "`ZipWriter` cria arquivos zip entrada por entrada; `ZipArchive` lê, lista e extrai.\nAo extrair, use `enclosed_name()`: ele recusa caminhos com `..` ou absolutos que escreveriam fora da pasta de destino (a RRS faz exatamente isso nos downloads).\nSuporta deflate, e opcionalmente bzip2, zstd e AES.",
        key_types: &["ZipWriter<W>", "ZipArchive<R>", "SimpleFileOptions", "ZipFile"],
        key_methods: &["ZipWriter::new(arquivo)", "zw.start_file(nome, opcoes)", "zw.write_all(..)", "zw.finish()", "ZipArchive::new(arquivo)", "arq.by_index(i)", "f.enclosed_name()"],
        example_code: r#"// Cargo.toml: zip = "2"
use std::io::{Read, Write};
use zip::write::SimpleFileOptions;

fn main() -> zip::result::ZipResult<()> {
    let caminho = std::env::temp_dir().join("projeto_rrs.zip");

    // Criar
    let mut zw = zip::ZipWriter::new(std::fs::File::create(&caminho)?);
    let opcoes = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zw.add_directory("src/", opcoes)?;
    zw.start_file("src/main.rs", opcoes)?;
    zw.write_all(b"fn main() { println!(\"oi\"); }\n")?;
    zw.start_file("Cargo.toml", opcoes)?;
    zw.write_all(b"[package]\nname = \"demo\"\nversion = \"0.1.0\"\n")?;
    zw.finish()?;

    // Ler e listar com segurança
    let mut arq = zip::ZipArchive::new(std::fs::File::open(&caminho)?)?;
    for i in 0..arq.len() {
        let mut f = arq.by_index(i)?;
        let Some(nome_seguro) = f.enclosed_name() else {
            println!("ignorado (caminho perigoso): {}", f.name());
            continue;
        };
        if f.is_file() {
            let mut conteudo = String::new();
            f.read_to_string(&mut conteudo)?;
            println!("{} ({} bytes): {}", nome_seguro.display(), f.size(), conteudo.lines().next().unwrap_or(""));
        }
    }
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"zip = "2""#),
        docs_url: "https://docs.rs/zip/latest/zip/",
    },
    RustLibItem {
        id: "crate_egui",
        name: "egui / eframe",
        category: LibCategory::Gui,
        summary: "Interface gráfica \"modo imediato\" em Rust puro: a própria RRS é feita com egui.",
        description: "Em vez de criar e atualizar widgets, você descreve a tela inteira a cada quadro: `if ui.button(\"Salvar\").clicked() { .. }`.\nO `eframe` abre a janela e roda no Windows, Linux, macOS e na web (WebAssembly).\nTem botões, campos de texto, sliders, tabelas, gráficos (egui_plot), imagens (egui_extras) e temas claro/escuro.",
        key_types: &["eframe::App", "egui::Context", "egui::Ui", "CentralPanel", "SidePanel", "Window"],
        key_methods: &["eframe::run_native(..)", "impl eframe::App { fn update(..) }", "ui.button(..).clicked()", "ui.text_edit_singleline(&mut s)", "ui.add(egui::Slider::new(..))", "ui.horizontal(|ui| ..)"],
        example_code: r#"// Cargo.toml: eframe = "0.31"
use eframe::egui;

#[derive(Default)]
struct Contador {
    nome: String,
    cliques: u32,
    volume: f32,
    escuro: bool,
}

impl eframe::App for Contador {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.escuro { egui::Visuals::dark() } else { egui::Visuals::light() });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Meu primeiro app com egui");
            ui.horizontal(|ui| {
                ui.label("Nome:");
                ui.text_edit_singleline(&mut self.nome);
            });
            if ui.button("Clique aqui").clicked() {
                self.cliques += 1;
            }
            ui.label(format!("Olá, {}! Você clicou {} vezes.", self.nome, self.cliques));
            ui.add(egui::Slider::new(&mut self.volume, 0.0..=100.0).text("volume"));
            ui.checkbox(&mut self.escuro, "Tema escuro");
            ui.separator();
            if ui.button("Zerar").clicked() {
                *self = Contador { escuro: self.escuro, ..Default::default() };
            }
        });
    }
}

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions::default();
    eframe::run_native("Contador", opcoes, Box::new(|_cc| Ok(Box::<Contador>::default())))
}
"#,
        is_std: false,
        cargo_dep: Some(r#"eframe = "0.31""#),
        docs_url: "https://docs.rs/egui/latest/egui/",
    },
    RustLibItem {
        id: "crate_iced",
        name: "iced",
        category: LibCategory::Gui,
        summary: "Interface gráfica no estilo Elm: estado, mensagens e uma função view que descreve a tela.",
        description: "No `iced` a tela é uma função do estado (`view`) e cada interação gera uma mensagem tratada em `update`. Isso deixa o fluxo de dados previsível.\nTem widgets prontos, temas, animações e roda em Windows, Linux, macOS e web. É usado pelo ambiente de desktop COSMIC.\nAlternativas: `egui` (modo imediato), `slint` (linguagem de interface própria) e `tauri` (HTML/CSS com backend Rust).",
        key_types: &["Element", "Task", "Theme", "widget::{button, column, row, text, text_input}"],
        key_methods: &["iced::application(titulo, update, view).run()", "fn update(&mut self, m: Msg)", "fn view(&self) -> Element<Msg>", "button(\"..\").on_press(Msg::X)", "text_input(\"..\", &v).on_input(Msg::Y)"],
        example_code: r#"// Cargo.toml: iced = "0.13"
use iced::widget::{button, column, row, text, text_input};
use iced::Element;

#[derive(Default)]
struct Tarefas {
    nova: String,
    lista: Vec<String>,
}

#[derive(Debug, Clone)]
enum Msg {
    Digitou(String),
    Adicionar,
    Remover(usize),
}

impl Tarefas {
    fn update(&mut self, m: Msg) {
        match m {
            Msg::Digitou(t) => self.nova = t,
            Msg::Adicionar if !self.nova.trim().is_empty() => self.lista.push(std::mem::take(&mut self.nova)),
            Msg::Adicionar => {}
            Msg::Remover(i) => {
                self.lista.remove(i);
            }
        }
    }

    fn view(&self) -> Element<Msg> {
        let entrada = row![
            text_input("Nova tarefa...", &self.nova).on_input(Msg::Digitou).on_submit(Msg::Adicionar),
            button("Adicionar").on_press(Msg::Adicionar),
        ]
        .spacing(8);
        let itens = self.lista.iter().enumerate().fold(column![].spacing(4), |col, (i, t)| {
            col.push(row![text(t), button("x").on_press(Msg::Remover(i))].spacing(8))
        });
        column![text("Minhas tarefas").size(24), entrada, itens].padding(16).spacing(12).into()
    }
}

fn main() -> iced::Result {
    iced::application("Tarefas", Tarefas::update, Tarefas::view).run()
}
"#,
        is_std: false,
        cargo_dep: Some(r#"iced = "0.13""#),
        docs_url: "https://docs.rs/iced/latest/iced/",
    },
    RustLibItem {
        id: "crate_tauri",
        name: "tauri",
        category: LibCategory::Gui,
        summary: "Apps de desktop e celular com interface em HTML/CSS/JS e lógica em Rust, gerando instaladores pequenos.",
        description: "O Tauri usa o navegador embutido do sistema (WebView2 no Windows) em vez de levar um Chromium inteiro como o Electron: os apps ficam com poucos MB.\nFunções Rust marcadas com `#[tauri::command]` são chamadas do JavaScript com `invoke(\"nome\", { args })`.\nCrie projetos com `cargo create-tauri-app`; o empacotador gera .msi/.exe, .dmg, .deb e APK.",
        key_types: &["tauri::Builder", "#[tauri::command]", "State<T>", "AppHandle", "Window"],
        key_methods: &["tauri::Builder::default()", ".invoke_handler(tauri::generate_handler![f])", ".manage(estado)", ".run(tauri::generate_context!())", "invoke(\"f\", {..}) (no JS)"],
        example_code: r#"// Cargo.toml (pasta src-tauri): tauri = "2", serde = { version = "1", features = ["derive"] }
// No JavaScript:  const r = await invoke("calcular_imc", { peso: 70, altura: 1.75 });
use std::sync::Mutex;

#[derive(Default)]
struct Historico(Mutex<Vec<f64>>);

#[derive(serde::Serialize)]
struct ResultadoImc {
    imc: f64,
    faixa: String,
}

#[tauri::command]
fn calcular_imc(peso: f64, altura: f64, historico: tauri::State<Historico>) -> Result<ResultadoImc, String> {
    if altura <= 0.0 {
        return Err("altura inválida".into());
    }
    let imc = peso / (altura * altura);
    historico.0.lock().unwrap().push(imc);
    let faixa = match imc {
        x if x < 18.5 => "abaixo do peso",
        x if x < 25.0 => "normal",
        x if x < 30.0 => "sobrepeso",
        _ => "obesidade",
    };
    Ok(ResultadoImc { imc, faixa: faixa.into() })
}

#[tauri::command]
fn quantos_calculos(historico: tauri::State<Historico>) -> usize {
    historico.0.lock().unwrap().len()
}

fn main() {
    tauri::Builder::default()
        .manage(Historico::default())
        .invoke_handler(tauri::generate_handler![calcular_imc, quantos_calculos])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o app");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"tauri = "2""#),
        docs_url: "https://docs.rs/tauri/latest/tauri/",
    },
    RustLibItem {
        id: "crate_actix_web",
        name: "actix-web",
        category: LibCategory::Net,
        summary: "Framework web maduro e muito rápido: rotas, JSON, estado compartilhado e middlewares.",
        description: "Rotas são funções assíncronas marcadas com `#[get(\"/caminho\")]`, `#[post(..)]`; extratores (`web::Path`, `web::Json`, `web::Data`) leem a requisição já tipada.\nEstá entre os frameworks web mais rápidos em benchmarks e roda sobre o tokio.\nAlternativas: `axum` (do time do tokio) e `rocket` (foco em ergonomia).",
        key_types: &["HttpServer", "App", "HttpResponse", "web::Json<T>", "web::Path<T>", "web::Data<T>"],
        key_methods: &["#[get(\"/\")] async fn ..", "HttpServer::new(|| App::new().service(..)).bind(..)?.run()", "web::Json(v)", "HttpResponse::Ok().json(..)", ".app_data(web::Data::new(..))"],
        example_code: r#"// Cargo.toml: actix-web = "4", serde = { version = "1", features = ["derive"] }
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone)]
struct Nota {
    texto: String,
}

struct Estado {
    notas: Mutex<Vec<Nota>>,
}

#[get("/notas")]
async fn listar(estado: web::Data<Estado>) -> impl Responder {
    HttpResponse::Ok().json(estado.notas.lock().unwrap().clone())
}

#[post("/notas")]
async fn criar(estado: web::Data<Estado>, nota: web::Json<Nota>) -> impl Responder {
    if nota.texto.trim().is_empty() {
        return HttpResponse::BadRequest().body("texto vazio");
    }
    estado.notas.lock().unwrap().push(nota.into_inner());
    HttpResponse::Created().finish()
}

#[get("/ola/{nome}")]
async fn ola(nome: web::Path<String>) -> impl Responder {
    format!("Olá, {nome}!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let estado = web::Data::new(Estado { notas: Mutex::new(vec![]) });
    println!("http://127.0.0.1:8080/notas");
    HttpServer::new(move || App::new().app_data(estado.clone()).service(listar).service(criar).service(ola))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
"#,
        is_std: false,
        cargo_dep: Some(r#"actix-web = "4""#),
        docs_url: "https://docs.rs/actix-web/latest/actix_web/",
    },
    RustLibItem {
        id: "crate_redb",
        name: "redb",
        category: LibCategory::Database,
        summary: "Banco chave-valor embutido em Rust puro, com transações ACID e tabelas tipadas, num único arquivo.",
        description: "O `redb` guarda dados num arquivo, como o SQLite, mas com API de chave-valor tipada (sem SQL) e sem código em C.\nTransações de escrita são atômicas e as de leitura não bloqueiam; ideal para configurações, caches e índices de apps de desktop.\nAlternativas: `sled` (chave-valor), `rusqlite` (SQL) e `fjall` (LSM-tree).",
        key_types: &["Database", "TableDefinition<K, V>", "WriteTransaction", "ReadTransaction"],
        key_methods: &["Database::create(caminho)", "db.begin_write()?", "tx.open_table(TABELA)?", "t.insert(k, v)?", "tx.commit()?", "db.begin_read()?", "t.get(k)?", "t.range(..)?"],
        example_code: r#"// Cargo.toml: redb = "2"
use redb::{Database, ReadableTable, TableDefinition};

const PONTOS: TableDefinition<&str, u64> = TableDefinition::new("pontos");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let caminho = std::env::temp_dir().join("placar.redb");
    let db = Database::create(&caminho)?;

    // Escrita em transação: ou grava tudo, ou nada
    let tx = db.begin_write()?;
    {
        let mut t = tx.open_table(PONTOS)?;
        for (jogador, pts) in [("ana", 1200), ("bruno", 950), ("carla", 1430)] {
            t.insert(jogador, pts)?;
        }
        let atual = t.get("bruno")?.map(|v| v.value()).unwrap_or(0);
        t.insert("bruno", atual + 100)?;
    }
    tx.commit()?;

    // Leitura
    let leitura = db.begin_read()?;
    let t = leitura.open_table(PONTOS)?;
    let mut placar: Vec<(String, u64)> = t
        .iter()?
        .filter_map(Result::ok)
        .map(|(k, v)| (k.value().to_string(), v.value()))
        .collect();
    placar.sort_by_key(|(_, p)| std::cmp::Reverse(*p));
    for (i, (nome, pts)) in placar.iter().enumerate() {
        println!("{}º {nome}: {pts}", i + 1);
    }
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"redb = "2""#),
        docs_url: "https://docs.rs/redb/latest/redb/",
    },
    RustLibItem {
        id: "crate_strum",
        name: "strum",
        category: LibCategory::Traits,
        summary: "Superpoderes para enums: converter de/para texto, listar todas as variantes e contar quantas existem.",
        description: "Com derives do `strum` um enum ganha `Display` e `FromStr` automáticos (`\"Vermelho\".parse()`), iteração sobre todas as variantes (`EnumIter`) e a contagem (`EnumCount`).\n`#[strum(serialize = \"...\")]` muda o texto de cada variante; `AsRefStr` e `IntoStaticStr` devolvem `&'static str` sem alocar.\nMuito útil para menus, configurações e opções de linha de comando.",
        key_types: &["Display", "EnumString", "EnumIter", "EnumCount", "AsRefStr", "IntoEnumIterator"],
        key_methods: &["#[derive(EnumIter, EnumString, Display)]", "Cor::iter()", "\"x\".parse::<Cor>()", "Cor::COUNT", "#[strum(serialize = \"..\")]", "v.as_ref()"],
        example_code: r#"// Cargo.toml: strum = { version = "0.26", features = ["derive"] }
use std::str::FromStr;
use strum::{AsRefStr, Display, EnumCount, EnumIter, EnumString, IntoEnumIterator};

#[derive(Debug, Clone, Copy, PartialEq, Display, EnumString, EnumIter, EnumCount, AsRefStr)]
enum Tema {
    #[strum(serialize = "escuro", to_string = "Escuro (padrão)")]
    Escuro,
    #[strum(serialize = "claro")]
    Claro,
    #[strum(serialize = "alto-contraste")]
    AltoContraste,
}

fn main() {
    println!("{} temas disponíveis:", Tema::COUNT);
    for t in Tema::iter() {
        println!("  - {t} ({})", t.as_ref());
    }

    for texto in ["claro", "alto-contraste", "neon"] {
        match Tema::from_str(texto) {
            Ok(t) => println!("{texto:?} → {t:?}"),
            Err(e) => println!("{texto:?} → erro: {e}"),
        }
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"strum = { version = "0.26", features = ["derive"] }"#),
        docs_url: "https://docs.rs/strum/latest/strum/",
    },
    RustLibItem {
        id: "crate_glam",
        name: "glam",
        category: LibCategory::GameDev,
        summary: "Matemática rápida para jogos e gráficos: vetores, matrizes e quaternions com SIMD (usado pelo Bevy).",
        description: "Tipos como `Vec2`, `Vec3`, `Mat4` e `Quat` com operadores sobrecarregados e funções de jogo prontas: produto escalar, normalizar, interpolar, rotacionar.\nUsa instruções SIMD da CPU quando disponíveis. É a base matemática do motor Bevy.\nPara álgebra linear geral (matrizes de qualquer tamanho), veja `nalgebra`.",
        key_types: &["Vec2", "Vec3", "Mat4", "Quat", "Affine3A"],
        key_methods: &["Vec3::new(x, y, z)", "a.dot(b) / a.cross(b)", "v.length() / normalize()", "a.lerp(b, t)", "Quat::from_rotation_y(ang)", "Mat4::from_scale_rotation_translation(..)", "m.transform_point3(p)"],
        example_code: r#"// Cargo.toml: glam = "0.29"
use glam::{Mat4, Quat, Vec2, Vec3};

fn main() {
    // Movimento 2D: posição += velocidade * tempo
    let mut pos = Vec2::new(0.0, 0.0);
    let vel = Vec2::new(3.0, 4.0);
    for _ in 0..10 {
        pos += vel * 0.1;
    }
    println!("posição: {pos}, velocidade: {} u/s", vel.length());

    // Inimigo "olhando" para o jogador
    let inimigo = Vec3::new(0.0, 0.0, 0.0);
    let jogador = Vec3::new(4.0, 0.0, 3.0);
    let direcao = (jogador - inimigo).normalize();
    println!("direção: {direcao}, distância: {:.2}", inimigo.distance(jogador));

    // O jogador está à frente do inimigo? (produto escalar)
    let frente = Vec3::Z;
    let angulo = frente.angle_between(direcao).to_degrees();
    println!("ângulo de visão: {angulo:.1}° (vê se < 60°: {})", angulo < 60.0);

    // Transformação completa: escala, rotação e translação
    let transf = Mat4::from_scale_rotation_translation(Vec3::splat(2.0), Quat::from_rotation_y(90f32.to_radians()), Vec3::new(10.0, 0.0, 0.0));
    println!("ponto transformado: {:.2}", transf.transform_point3(Vec3::X));

    // Interpolação suave (câmera seguindo o jogador)
    let camera = Vec3::ZERO.lerp(jogador, 0.25);
    println!("câmera: {camera}");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"glam = "0.29""#),
        docs_url: "https://docs.rs/glam/latest/glam/",
    },
    RustLibItem {
        id: "crate_nalgebra",
        name: "nalgebra",
        category: LibCategory::Data,
        summary: "Álgebra linear completa: matrizes de qualquer tamanho, sistemas lineares, inversa, determinante e decomposições.",
        description: "O `nalgebra` cobre de vetores 3D a matrizes dinâmicas grandes, com tamanhos conferidos na compilação quando conhecidos (`Matrix3`) ou em tempo de execução (`DMatrix`).\nResolve sistemas lineares, calcula inversa, determinante, autovalores e decomposições LU, QR e SVD.\nUsado em robótica, física (rapier), visão computacional e engenharia.",
        key_types: &["Matrix3", "Vector3", "DMatrix", "DVector", "Rotation3", "Point3"],
        key_methods: &["Matrix3::new(..)", "m.determinant()", "m.try_inverse()", "m.lu().solve(&b)", "m.transpose()", "m * v", "m.symmetric_eigen()", "DMatrix::from_row_slice(l, c, &dados)"],
        example_code: r#"// Cargo.toml: nalgebra = "0.33"
use nalgebra::{DMatrix, DVector, Matrix3, Vector3};

fn main() {
    // Sistema linear:  2x + y - z = 8 ; -3x - y + 2z = -11 ; -2x + y + 2z = -3
    let a = Matrix3::new(2.0, 1.0, -1.0, -3.0, -1.0, 2.0, -2.0, 1.0, 2.0);
    let b = Vector3::new(8.0, -11.0, -3.0);
    match a.lu().solve(&b) {
        Some(x) => println!("x = {:.2}, y = {:.2}, z = {:.2}", x[0], x[1], x[2]),
        None => println!("sem solução única"),
    }
    println!("determinante: {:.2}", a.determinant());
    if let Some(inv) = a.try_inverse() {
        println!("A·A⁻¹ ≈ identidade? {}", (a * inv - Matrix3::identity()).norm() < 1e-9);
    }

    // Regressão linear (mínimos quadrados): y ≈ a + b·x
    let xs = [1.0, 2.0, 3.0, 4.0, 5.0];
    let ys = [2.1, 3.9, 6.2, 7.8, 10.1];
    let x = DMatrix::from_fn(xs.len(), 2, |i, j| if j == 0 { 1.0 } else { xs[i] });
    let y = DVector::from_row_slice(&ys);
    let coef = (x.transpose() * &x).try_inverse().unwrap() * x.transpose() * y;
    println!("y ≈ {:.3} + {:.3}·x", coef[0], coef[1]);
}
"#,
        is_std: false,
        cargo_dep: Some(r#"nalgebra = "0.33""#),
        docs_url: "https://docs.rs/nalgebra/latest/nalgebra/",
    },
    RustLibItem {
        id: "crate_macroquad",
        name: "macroquad",
        category: LibCategory::GameDev,
        summary: "Jogos 2D simples e rápidos de começar, sem configuração: desenhe, leia o teclado e pronto.",
        description: "O `macroquad` é inspirado no raylib: uma função `main` assíncrona com um laço que desenha a cada quadro.\nFunciona em Windows, Linux, macOS, web e celular, sem dependências de sistema. Ótimo para aprender e para game jams.\nPara jogos maiores, com ECS e editor de cenas, veja `bevy`.",
        key_types: &["Color", "Vec2", "Texture2D", "KeyCode", "Rect"],
        key_methods: &["#[macroquad::main(\"Título\")]", "clear_background(cor)", "draw_circle(x, y, r, cor)", "draw_text(..)", "is_key_down(KeyCode::Left)", "get_frame_time()", "next_frame().await"],
        example_code: r#"// Cargo.toml: macroquad = "0.4"
use macroquad::prelude::*;

#[macroquad::main("Pegue as moedas")]
async fn main() {
    let mut jogador = vec2(screen_width() / 2.0, screen_height() / 2.0);
    let mut moeda = vec2(100.0, 100.0);
    let mut pontos = 0;
    let velocidade = 300.0;

    loop {
        let dt = get_frame_time();
        if is_key_down(KeyCode::Left) { jogador.x -= velocidade * dt; }
        if is_key_down(KeyCode::Right) { jogador.x += velocidade * dt; }
        if is_key_down(KeyCode::Up) { jogador.y -= velocidade * dt; }
        if is_key_down(KeyCode::Down) { jogador.y += velocidade * dt; }

        if jogador.distance(moeda) < 30.0 {
            pontos += 1;
            moeda = vec2(rand::gen_range(20.0, screen_width() - 20.0), rand::gen_range(20.0, screen_height() - 20.0));
        }

        clear_background(Color::from_rgba(20, 24, 34, 255));
        draw_circle(moeda.x, moeda.y, 12.0, GOLD);
        draw_circle(jogador.x, jogador.y, 20.0, ORANGE);
        draw_text(&format!("Pontos: {pontos}"), 20.0, 40.0, 32.0, WHITE);
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        next_frame().await;
    }
}
"#,
        is_std: false,
        cargo_dep: Some(r#"macroquad = "0.4""#),
        docs_url: "https://docs.rs/macroquad/latest/macroquad/",
    },
    RustLibItem {
        id: "crate_argon2",
        name: "argon2",
        category: LibCategory::Security,
        summary: "Guardar senhas do jeito certo: hash Argon2id com sal aleatório (vencedor da Password Hashing Competition).",
        description: "Senhas nunca devem ser guardadas em texto nem com SHA-256 simples. O Argon2id é lento de propósito e usa muita memória, o que dificulta ataques com GPU.\nO resultado (formato PHC) já traz o algoritmo, os parâmetros e o sal: guarde essa string inteira no banco.\nPara conferir o login, use `verify_password`, que compara em tempo constante.",
        key_types: &["Argon2", "PasswordHash", "SaltString", "PasswordHasher", "PasswordVerifier"],
        key_methods: &["SaltString::generate(&mut OsRng)", "Argon2::default().hash_password(senha, &sal)?.to_string()", "PasswordHash::new(&guardado)?", "argon2.verify_password(senha, &hash).is_ok()"],
        example_code: r#"// Cargo.toml: argon2 = "0.5"
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

fn cadastrar(senha: &str) -> String {
    let sal = SaltString::generate(&mut OsRng);
    Argon2::default().hash_password(senha.as_bytes(), &sal).expect("falha no hash").to_string()
}

fn login(senha_digitada: &str, guardado: &str) -> bool {
    match PasswordHash::new(guardado) {
        Ok(hash) => Argon2::default().verify_password(senha_digitada.as_bytes(), &hash).is_ok(),
        Err(_) => false,
    }
}

fn main() {
    let guardado = cadastrar("correto-cavalo-bateria-grampo");
    println!("guardado no banco: {guardado}");
    println!("login certo:  {}", login("correto-cavalo-bateria-grampo", &guardado));
    println!("login errado: {}", login("123456", &guardado));

    // Mesma senha, hashes diferentes (sal aleatório)
    println!("hashes iguais? {}", cadastrar("abc") == cadastrar("abc"));
}
"#,
        is_std: false,
        cargo_dep: Some(r#"argon2 = "0.5""#),
        docs_url: "https://docs.rs/argon2/latest/argon2/",
    },
    RustLibItem {
        id: "crate_aes_gcm",
        name: "aes-gcm",
        category: LibCategory::Security,
        summary: "Criptografia simétrica autenticada (AES-256-GCM) em Rust puro, auditada, do projeto RustCrypto.",
        description: "AES-GCM cifra e ao mesmo tempo protege contra alteração: se alguém mexer num byte, a decifragem falha.\nCada mensagem precisa de um nonce único (12 bytes) para a mesma chave; guarde-o junto com o texto cifrado (não é segredo).\nA chave de 32 bytes deve vir de um gerador seguro ou de uma senha passada por Argon2/PBKDF2.",
        key_types: &["Aes256Gcm", "Key<Aes256Gcm>", "Nonce", "AeadCore", "KeyInit"],
        key_methods: &["Aes256Gcm::generate_key(OsRng)", "Aes256Gcm::new(&chave)", "Aes256Gcm::generate_nonce(&mut OsRng)", "cifra.encrypt(&nonce, dados)", "cifra.decrypt(&nonce, cifrado)"],
        example_code: r#"// Cargo.toml: aes-gcm = "0.10"
use aes_gcm::aead::{Aead, AeadCore, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Nonce};

fn main() -> Result<(), aes_gcm::Error> {
    let chave = Aes256Gcm::generate_key(OsRng);
    let cifra = Aes256Gcm::new(&chave);

    let nonce = Aes256Gcm::generate_nonce(&mut OsRng); // 12 bytes, único por mensagem
    let mensagem = "anotação secreta: senha do Wi-Fi é ...";
    let cifrado = cifra.encrypt(&nonce, mensagem.as_bytes())?;
    println!("cifrado ({} bytes): {:02x?}…", cifrado.len(), &cifrado[..12]);

    // Guarde nonce + cifrado juntos
    let mut pacote = nonce.to_vec();
    pacote.extend_from_slice(&cifrado);

    // Decifrar
    let (n, c) = pacote.split_at(12);
    let claro = cifra.decrypt(Nonce::from_slice(n), c)?;
    println!("decifrado: {}", String::from_utf8_lossy(&claro));

    // Qualquer alteração é detectada
    let mut adulterado = pacote.clone();
    *adulterado.last_mut().unwrap() ^= 1;
    let (n2, c2) = adulterado.split_at(12);
    println!("adulterado aceito? {}", cifra.decrypt(Nonce::from_slice(n2), c2).is_ok());
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"aes-gcm = "0.10""#),
        docs_url: "https://docs.rs/aes-gcm/latest/aes_gcm/",
    },
    RustLibItem {
        id: "crate_rustyline",
        name: "rustyline",
        category: LibCategory::Gui,
        summary: "Linha de comando interativa (REPL) com histórico, setas, Ctrl+R e edição como no terminal do Linux.",
        description: "O `rustyline` lê linhas do usuário com edição completa: setas, Home/End, histórico salvo em arquivo, busca com Ctrl+R e Ctrl+C/Ctrl+D tratados.\nÉ a base de REPLs como os de linguagens de script e de clientes de banco de dados.\nDá para adicionar autocompletar e realce de sintaxe implementando traits do crate.",
        key_types: &["DefaultEditor", "Editor<H, I>", "ReadlineError", "Helper"],
        key_methods: &["DefaultEditor::new()?", "rl.readline(\"> \")", "rl.add_history_entry(&linha)?", "rl.load_history(arq) / save_history(arq)", "Err(ReadlineError::Interrupted)"],
        example_code: r#"// Cargo.toml: rustyline = "14"
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

fn avaliar(linha: &str) -> String {
    let partes: Vec<&str> = linha.split_whitespace().collect();
    match partes.as_slice() {
        ["soma", nums @ ..] => nums.iter().filter_map(|n| n.parse::<f64>().ok()).sum::<f64>().to_string(),
        ["inverte", resto @ ..] => resto.join(" ").chars().rev().collect(),
        ["ajuda"] => "comandos: soma <n...>, inverte <texto>, sair".into(),
        _ => format!("não conheço: {linha}"),
    }
}

fn main() -> rustyline::Result<()> {
    let mut rl = DefaultEditor::new()?;
    let historico = std::env::temp_dir().join("repl_rrs.txt");
    let _ = rl.load_history(&historico);
    println!("Mini REPL (digite ajuda; setas trazem comandos anteriores)");
    loop {
        match rl.readline("rrs> ") {
            Ok(linha) => {
                let linha = linha.trim();
                if linha == "sair" {
                    break;
                }
                if !linha.is_empty() {
                    rl.add_history_entry(linha)?;
                    println!("{}", avaliar(linha));
                }
            }
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(e) => {
                eprintln!("erro: {e}");
                break;
            }
        }
    }
    rl.save_history(&historico)
}
"#,
        is_std: false,
        cargo_dep: Some(r#"rustyline = "14""#),
        docs_url: "https://docs.rs/rustyline/latest/rustyline/",
    },
    RustLibItem {
        id: "crate_unicode_segmentation",
        name: "unicode-segmentation",
        category: LibCategory::Text,
        summary: "Contar e cortar texto como o usuário enxerga (grafemas): emojis compostos, acentos combinados e palavras.",
        description: "Um \"caractere visível\" pode ser vários `char`: 👨‍👩‍👧 são 5 chars, e \"é\" pode ser \"e\" + acento combinado.\n`graphemes(true)` divide o texto em grafemas, do jeito que o cursor de um editor anda; `unicode_words()` separa palavras seguindo o padrão Unicode.\nUse para limitar tamanho de nomes, cortar textos sem quebrar emojis e inverter strings corretamente.",
        key_types: &["UnicodeSegmentation", "Graphemes", "UnicodeWords"],
        key_methods: &["s.graphemes(true)", "s.graphemes(true).count()", "s.unicode_words()", "s.grapheme_indices(true)", "s.split_word_bounds()"],
        example_code: r#"// Cargo.toml: unicode-segmentation = "1"
use unicode_segmentation::UnicodeSegmentation;

fn cortar(texto: &str, limite: usize) -> String {
    let g: Vec<&str> = texto.graphemes(true).collect();
    if g.len() <= limite { texto.to_string() } else { format!("{}…", g[..limite].concat()) }
}

fn main() {
    let familia = "👨‍👩‍👧";
    let acento = "e\u{301}"; // e + acento agudo combinado = é
    for t in [familia, acento, "🇧🇷", "Rust"] {
        println!(
            "{t}: {} bytes, {} chars, {} grafemas",
            t.len(),
            t.chars().count(),
            t.graphemes(true).count()
        );
    }

    // Inverter sem quebrar emojis nem acentos
    let frase = "Olá 👋🏽 mundo";
    let errada: String = frase.chars().rev().collect();
    let certa: String = frase.graphemes(true).rev().collect();
    println!("por chars: {errada}\npor grafemas: {certa}");

    println!("{}", cortar("Apelido muito comprido 🦀🦀🦀", 10));
    let palavras: Vec<&str> = "Rust, a linguagem-mais-amada (de novo)!".unicode_words().collect();
    println!("{palavras:?}");
}
"#,
        is_std: false,
        cargo_dep: Some(r#"unicode-segmentation = "1""#),
        docs_url: "https://docs.rs/unicode-segmentation/latest/unicode_segmentation/",
    },
    RustLibItem {
        id: "crate_smallvec",
        name: "smallvec",
        category: LibCategory::Collections,
        summary: "Vetor que guarda os primeiros N itens na pilha e só vai para a heap quando passa disso.",
        description: "Muitas listas no mundo real são quase sempre pequenas (argumentos, filhos de um nó, tags). `SmallVec<[T; N]>` evita alocar memória nesses casos.\nTem praticamente a mesma API do `Vec` e \"transborda\" para a heap de forma transparente quando cresce.\nMeça antes de trocar: para listas grandes um `Vec` comum é igual ou melhor.",
        key_types: &["SmallVec<[T; N]>", "smallvec!", "Array"],
        key_methods: &["SmallVec::<[T; 4]>::new()", "smallvec![a, b]", "v.push(x)", "v.spilled() -> bool", "v.inline_size()", "v.into_vec()"],
        example_code: r#"// Cargo.toml: smallvec = "1"
use smallvec::{smallvec, SmallVec};

#[derive(Debug)]
struct Arquivo {
    nome: String,
    // Quase todo arquivo tem até 4 etiquetas: ficam dentro da própria struct, sem alocar
    etiquetas: SmallVec<[&'static str; 4]>,
}

fn main() {
    let mut a = Arquivo { nome: "main.rs".into(), etiquetas: smallvec!["rust", "código"] };
    println!("{a:?} | na heap? {}", a.etiquetas.spilled());

    a.etiquetas.extend(["importante", "revisar"]);
    println!("4 etiquetas, na heap? {}", a.etiquetas.spilled());

    a.etiquetas.push("extra"); // passou de 4: agora aloca
    println!("5 etiquetas, na heap? {} | {:?}", a.etiquetas.spilled(), a.etiquetas);

    // Mesma API do Vec
    a.etiquetas.retain(|e| *e != "extra");
    a.etiquetas.sort_unstable();
    println!("{} → {:?}", a.nome, a.etiquetas.as_slice());
    println!("tamanho da struct: {} bytes", std::mem::size_of::<Arquivo>());
}
"#,
        is_std: false,
        cargo_dep: Some(r#"smallvec = "1""#),
        docs_url: "https://docs.rs/smallvec/latest/smallvec/",
    },
    RustLibItem {
        id: "crate_scraper",
        name: "scraper",
        category: LibCategory::Net,
        summary: "Ler páginas HTML e extrair dados com seletores CSS (como no navegador), usando o mesmo parser do Firefox.",
        description: "O `scraper` interpreta HTML (mesmo malformado) com o `html5ever` do projeto Servo e permite buscar elementos com seletores CSS: `\"div.preco > span\"`, `\"a[href]\"`.\nCombine com `reqwest` para baixar a página. Respeite o `robots.txt` e os termos de uso dos sites.",
        key_types: &["Html", "Selector", "ElementRef"],
        key_methods: &["Html::parse_document(html)", "Selector::parse(\"css\")?", "doc.select(&sel)", "el.text().collect::<String>()", "el.value().attr(\"href\")", "el.inner_html()"],
        example_code: r##"// Cargo.toml: scraper = "0.20"
use scraper::{Html, Selector};

fn main() {
    let html = r#"
        <html><body>
          <h1>Loja de Teste</h1>
          <div class="produto"><span class="nome">Teclado</span><span class="preco">R$ 199,90</span><a href="/p/1">ver</a></div>
          <div class="produto"><span class="nome">Mouse</span><span class="preco">R$ 89,00</span><a href="/p/2">ver</a></div>
          <div class="produto esgotado"><span class="nome">Monitor</span><span class="preco">—</span></div>
        </body></html>"#;

    let doc = Html::parse_document(html);
    let titulo = Selector::parse("h1").unwrap();
    let produto = Selector::parse("div.produto:not(.esgotado)").unwrap();
    let nome = Selector::parse(".nome").unwrap();
    let preco = Selector::parse(".preco").unwrap();
    let link = Selector::parse("a[href]").unwrap();

    if let Some(h1) = doc.select(&titulo).next() {
        println!("Página: {}", h1.text().collect::<String>());
    }
    for p in doc.select(&produto) {
        let n = p.select(&nome).next().map(|e| e.text().collect::<String>()).unwrap_or_default();
        let v = p.select(&preco).next().map(|e| e.text().collect::<String>()).unwrap_or_default();
        let href = p.select(&link).next().and_then(|a| a.value().attr("href")).unwrap_or("-");
        println!("{n:<10} {v:>10}  {href}");
    }
}
"##,
        is_std: false,
        cargo_dep: Some(r#"scraper = "0.20""#),
        docs_url: "https://docs.rs/scraper/latest/scraper/",
    },
    RustLibItem {
        id: "crate_plotters",
        name: "plotters",
        category: LibCategory::Data,
        summary: "Gráficos em Rust puro (linhas, barras, dispersão, histogramas) salvos em PNG ou SVG.",
        description: "O `plotters` desenha gráficos em vários \"backends\": imagem PNG, SVG, a janela de um app ou um canvas na web.\nVocê define o eixo com `ChartBuilder`, desenha séries com `LineSeries`, `PointSeries` ou `Histogram` e pronto.\nBom para relatórios automáticos, dashboards e análise de dados junto com `polars`.",
        key_types: &["BitMapBackend", "SVGBackend", "ChartBuilder", "LineSeries", "PointSeries", "IntoDrawingArea"],
        key_methods: &["BitMapBackend::new(arq, (l, a)).into_drawing_area()", "area.fill(&WHITE)?", "ChartBuilder::on(&area).build_cartesian_2d(x, y)?", "chart.configure_mesh().draw()?", "chart.draw_series(LineSeries::new(..))?", "area.present()?"],
        example_code: r#"// Cargo.toml: plotters = "0.3"
use plotters::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let caminho = std::env::temp_dir().join("grafico_rrs.png");
    let area = BitMapBackend::new(&caminho, (800, 480)).into_drawing_area();
    area.fill(&WHITE)?;

    let mut grafico = ChartBuilder::on(&area)
        .caption("Seno e cosseno", ("sans-serif", 28))
        .margin(15)
        .x_label_area_size(35)
        .y_label_area_size(45)
        .build_cartesian_2d(0f64..6.3f64, -1.2f64..1.2f64)?;
    grafico.configure_mesh().x_desc("x (rad)").y_desc("valor").draw()?;

    let pontos: Vec<f64> = (0..=630).map(|i| i as f64 / 100.0).collect();
    grafico
        .draw_series(LineSeries::new(pontos.iter().map(|x| (*x, x.sin())), &BLUE))?
        .label("sen(x)")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], BLUE));
    grafico
        .draw_series(LineSeries::new(pontos.iter().map(|x| (*x, x.cos())), &RED))?
        .label("cos(x)")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED));
    grafico.configure_series_labels().border_style(BLACK).draw()?;

    area.present()?;
    println!("gráfico salvo em {}", caminho.display());
    Ok(())
}
"#,
        is_std: false,
        cargo_dep: Some(r#"plotters = "0.3""#),
        docs_url: "https://docs.rs/plotters/latest/plotters/",
    },
];

/// Busca bibliotecas por texto de pesquisa e categoria.
pub fn search_libs(query: &str, category_filter: &str) -> Vec<&'static RustLibItem> {
    let q = query.trim().to_lowercase();
    RUST_LIBS
        .iter()
        .filter(|lib| {
            let cat_ok = category_filter.eq_ignore_ascii_case("todas")
                || lib.category.label().to_lowercase().contains(&category_filter.to_lowercase());
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                true
            } else {
                lib.name.to_lowercase().contains(&q)
                    || lib.summary.to_lowercase().contains(&q)
                    || lib.description.to_lowercase().contains(&q)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_de_bibliotecas_tem_itens_validos() {
        assert!(RUST_LIBS.len() >= 120, "devem existir pelo menos 120 bibliotecas documentadas (atual: {})", RUST_LIBS.len());
        let mut ids = std::collections::HashSet::new();
        for lib in RUST_LIBS {
            assert!(ids.insert(lib.id), "id repetido: {}", lib.id);
            assert!(!lib.name.is_empty());
            assert!(!lib.summary.is_empty());
            assert!(!lib.description.is_empty());
            assert!(lib.example_code.contains("fn main(") || lib.example_code.contains("_main!("), "o exemplo de {} deve ter uma main()", lib.id);
            assert!(!lib.key_types.is_empty() || !lib.key_methods.is_empty());
        }
    }

    /// Todo exemplo é Rust válido (conferido pelo mesmo `syn` do Estúdio) e nenhum é só um `println!`.
    #[test]
    fn exemplos_tem_sintaxe_valida_e_conteudo_de_verdade() {
        for lib in RUST_LIBS {
            if let Err(e) = crate::estudio::conferir_rust(lib.example_code) {
                panic!("exemplo de {} com erro na linha {}: {}", lib.id, e.linha, e.mensagem);
            }
            let linhas = lib.example_code.lines().filter(|l| !l.trim().is_empty() && !l.trim().starts_with("//")).count();
            assert!(linhas >= 8, "exemplo de {} tem só {linhas} linhas de código", lib.id);
        }
        for cat in ["texto", "traits", "segurança", "ciência", "interfaces"] {
            assert!(search_libs("", cat).len() >= 4, "categoria {cat} com poucos itens");
        }
    }

    #[test]
    fn capitulos_do_livro_oficial_estao_completos() {
        assert_eq!(RUST_BOOK_CHAPTERS.len(), 21, "o livro oficial (edição atual) tem 21 capítulos");
        for (i, ch) in RUST_BOOK_CHAPTERS.iter().enumerate() {
            assert_eq!(ch.number, i + 1, "capítulos em ordem e sem buraco");
            assert!(
                ch.web_url_en.contains(&format!("/ch{:02}-00-", ch.number)),
                "link em inglês do capítulo {} aponta para outro capítulo",
                ch.number
            );
            assert!(!ch.title.is_empty());
            assert!(!ch.summary.is_empty());
            assert!(!ch.topics.is_empty());
            assert!(ch.web_url_en.starts_with("https://"));
            assert!(ch.web_url_pt.starts_with("https://"));
        }
    }

    #[test]
    fn busca_de_bibliotecas_funciona() {
        let hashmap_results = search_libs("hashmap", "todas");
        assert!(hashmap_results.iter().any(|lib| lib.id == "std_hashmap"));

        let sync_results = search_libs("", "concorrência");
        assert!(sync_results.len() >= 4);

        let gamedev_results = search_libs("", "jogos");
        assert!(gamedev_results.len() >= 2);
    }
}
