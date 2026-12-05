//! Textos em inglês das lições, da Biblioteca Rust e dos capítulos do Livro (pendência B5 da
//! revisão de 25/10). O português continua em `learn.rs` e `rust_lib.rs`; aqui ficam só as
//! traduções, pela chave (`id` da lição/biblioteca ou número do capítulo). Os testes exigem uma
//! tradução para cada item. O código dos exemplos continua em português (nomes de variáveis).

use crate::i18n::Lang;

pub struct LicaoEn {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub explanation: &'static str,
    pub challenge: &'static str,
}

pub struct LibEn {
    pub id: &'static str,
    pub summary: &'static str,
    pub description: &'static str,
}

pub static LICOES: &[LicaoEn] = &[
    LicaoEn {
        id: "ola_mundo",
        title: "1. Hello, World & Your First Program",
        summary: "Meet the main() function, printing macros and how Rust shows messages.",
        explanation: "In Rust, every executable program starts in the `fn main()` function.\nThe line `println!(\"...\");` prints text to the terminal. The exclamation mark `!` means `println!` is a macro, a powerful Rust tool that checks formats and types at compile time with no speed cost.\n\nKey points:\n• `fn` declares a new function.\n• `main()` is the official starting point.\n• Every statement in Rust ends with a semicolon `;`.",
        challenge: "Change the text to include your name and print a personalized greeting.",
    },
    LicaoEn {
        id: "variaveis_mut",
        title: "2. Variables & Immutability",
        summary: "Find out why Rust variables are immutable by default and when to use `mut`.",
        explanation: "In many languages any variable can be changed at any time, which causes bugs that are hard to track down.\nIn Rust, variables declared with `let` are immutable by default. If you try to change the value, the compiler refuses before the program even runs!\n\nTo allow the value to change, declare it explicitly with `let mut` (for mutable).\nThis makes the code self-explanatory: whoever reads it knows exactly what can and cannot change.",
        challenge: "Create a mutable variable `let mut ouro = 100;` (gold), buy an item by subtracting 35 coins and print the result.",
    },
    LicaoEn {
        id: "tipos_basicos",
        title: "3. Data Types & Calculations",
        summary: "Integers, decimals, booleans and safe explicit conversion.",
        explanation: "Rust is strongly typed:\n• Integers: `i32` (signed 32-bit number, the default), `u32` (unsigned, positive only), `i64`, `u64`.\n• Decimals: `f64` (double precision, the default) and `f32`.\n• Booleans: `bool` (`true` or `false`).\n• Text: `&str` (a text slice) and `String` (growable, mutable text).\n\nRust never performs accidental automatic type conversions. To convert numbers, use the `as` keyword (e.g. `num as f64`).",
        challenge: "Compute the average of a player's 3 scores: nota1 = 8.5, nota2 = 9.0, nota3 = 7.5, and print the formatted average.",
    },
    LicaoEn {
        id: "funcoes",
        title: "4. Functions & Elegant Returns",
        summary: "Learn to write clean functions that return an expression without the `return` keyword.",
        explanation: "Functions are defined with `fn name(parameter: Type) -> ReturnType`.\nRust makes a special distinction between statements (ending with `;`) and expressions (no `;`).\nThe last line of a function, if it has no semicolon, is automatically the returned value! You can still use an explicit `return` to leave early, but the idiomatic way is to use expressions.",
        challenge: "Write a function `fn calcular_area_retangulo(largura: f64, altura: f64) -> f64` (rectangle area) and use it inside `main()`.",
    },
    LicaoEn {
        id: "controle_fluxo",
        title: "5. Conditions & The Power of `match`",
        summary: "Decisions with `if/else` and the exhaustive pattern matcher `match`.",
        explanation: "In Rust, `if/else` can be used both to control flow and as an expression that assigns values:\n`let status = if vida > 0 { \"vivo\" } else { \"derrotado\" };`\n\nAnd `match` is much safer than the switch/case of other languages: the compiler checks that you covered every possible case! If you forget one, the code does not even compile.",
        challenge: "Add another case to the `match` for level 10 with the title 'Grão-Mestre' (Grandmaster) and test it with level 10.",
    },
    LicaoEn {
        id: "lacos_repeticao",
        title: "6. Loops (`for`, `while`)",
        summary: "Safe and expressive iteration over ranges and collections.",
        explanation: "In Rust we rarely write loops with manual indexes that can go out of bounds.\n`for` iterates directly over ranges such as `1..=5` or over collections of items.\n`while` repeats as long as a condition is true.\nAnd `loop` repeats forever until you run a `break`.",
        challenge: "Write a loop that prints the 7 times table from 1 to 10 using `for`.",
    },
    LicaoEn {
        id: "structs_e_metodos",
        title: "7. Structures (`struct`) & Methods (`impl`)",
        summary: "Create your own data types with fields and associated behavior.",
        explanation: "`structs` let you group related data.\nTo add methods (behavior) to your struct, we use an `impl` block.\nThe first parameter of a method is `&self` (reading the data) or `&mut self` (when the method changes the struct's fields).",
        challenge: "Add a field `quantidade: u32` (quantity) to the struct and a method `fn vender(&mut self) -> bool` (sell) that decreases the stock.",
    },
    LicaoEn {
        id: "vetores_colecoes",
        title: "8. Vectors & Dynamic Collections",
        summary: "Dynamic lists that grow and shrink with memory safety.",
        explanation: "A `Vec<T>` is a list that stores elements of the same type on the heap.\nWe create one with `vec![1, 2, 3]` or `Vec::new()`.\nYou can add elements with `.push()`, get the size with `.len()` and iterate with `.iter()`, quickly and safely.",
        challenge: "Create a vector with 5 scores, compute the total and show the highest score.",
    },
    LicaoEn {
        id: "option_e_result",
        title: "9. No Null: `Option` and `Result`",
        summary: "The end of NullPointerException crashes: learn to handle missing values and errors.",
        explanation: "The inventor of the null pointer called it his 'billion-dollar mistake'.\nRust has no null!\n• For values that may be missing: `Option<T>` with `Some(value)` or `None`.\n• For operations that may fail: `Result<T, E>` with `Ok(result)` or `Err(reason)`.\n\nThe compiler forces you to handle the error case, so the program never breaks without warning.",
        challenge: "Change the call to divide by 0.0 and see how Rust handles the error gracefully without crashing.",
    },
    LicaoEn {
        id: "mini_jogo",
        title: "10. Mini-Project: Guessing Game",
        summary: "A complete interactive game combining variables, conditions, loops and logic.",
        explanation: "Congratulations on getting this far!\nIn this mini-project we combine everything you have learned (functions, mutable variables, loops, conditions and formatting) to build a complete guessing game.\n\nYou can edit the rules, add more attempts and add new challenges to the code!",
        challenge: "Change `numero_secreto` (the secret number) to another value and test it with new guesses in the vector.",
    },
    LicaoEn {
        id: "posse_e_emprestimo",
        title: "11. Ownership & Borrowing (&)",
        summary: "The heart of Rust: how the compiler manages memory without a garbage collector.",
        explanation: "In Rust, every value has a single 'owner'. When the owner goes out of scope, the memory is freed automatically (Drop).\nIf you pass a String variable to another function or variable, ownership is 'moved' and the original no longer exists!\nTo reuse the value without moving it, we 'borrow' it with immutable references `&T` or mutable references `&mut T`.\nGolden rule: you can have any number of read references `&` OR exactly one write reference `&mut`, never both at the same time.",
        challenge: "Write a function `fn duplicar_texto(s: &mut String)` that appends a space and repeats the content of `s`.",
    },
    LicaoEn {
        id: "traits_e_interfaces",
        title: "12. Traits: Contracts and Polymorphism",
        summary: "Define behavior shared by different types without classic inheritance.",
        explanation: "Rust has no class inheritance (`class Dog extends Animal`). Instead, we use `traits`!\nA trait defines a set of methods that a type must implement. It is the equivalent of interfaces in other languages, but much more powerful and safe.\nWe can use traits for polymorphism with `impl Trait` or dynamic dispatch with `&dyn Trait`.",
        challenge: "Create a struct `Livro { titulo: String, paginas: u32 }` (a book), implement `Descrevivel` for it and test it with `exibir_item`.",
    },
    LicaoEn {
        id: "tipos_genericos",
        title: "13. Generic Types (`<T>`)",
        summary: "Write flexible, reusable code for many types at zero runtime cost.",
        explanation: "Generics let you write functions, structs and enums that work with any data type without duplicating code.\nIn Rust, generics use 'monomorphization': the compiler generates an optimized machine-code copy for each concrete type used, so there is no performance loss compared with hand-written code!\nWe can restrict generics with 'trait bounds': `<T: Display>` or `<T: PartialOrd>`.",
        challenge: "Add a method `fn trocar(&mut self)` (swap) to the `Par<T>` struct to reverse the order of its two elements.",
    },
    LicaoEn {
        id: "closures_lambdas",
        title: "14. Closures (Anonymous Functions & Lambdas)",
        summary: "Pass logic as an argument, capture variables from the environment and build elegant pipelines.",
        explanation: "Closures are anonymous functions that you can store in variables or pass as arguments to other functions.\nThe syntax uses vertical bars: `|param1, param2| { body }`.\nWhat makes closures special is that they can capture variables from the scope where they were created (by immutable reference, by mutable reference or by `move`).",
        challenge: "Create a closure `let aplicar_desconto = |preco: f64| preco * 0.85;` (apply discount) and compute the price of R$ 200.00 with a 15% discount.",
    },
    LicaoEn {
        id: "iteradores_avancados",
        title: "15. Functional Iterators (`map`, `filter`, `fold`)",
        summary: "Process collections declaratively and expressively, without manual loops.",
        explanation: "In Rust, iterators are lazy: nothing is computed until you consume the iterator with `.collect()`, `.sum()` or `.for_each()`.\nMethods such as `.map()`, `.filter()`, `.take()` and `.fold()` transform data streams with maximum efficiency, often beating manual loops in speed thanks to LLVM vectorization.",
        challenge: "Add a filter that keeps only odd numbers greater than 3 and multiply them all together.",
    },
    LicaoEn {
        id: "concorrencia_threads",
        title: "16. Safe Concurrency with Threads",
        summary: "Run tasks in parallel on several CPU cores with no risk of data races.",
        explanation: "Rust guarantees 'Fearless Concurrency': the compiler prevents data races at compile time!\nWith `std::thread::spawn` we start a new operating system thread.\nThe `.join()` method waits for the thread to finish and collects its result.",
        challenge: "Create a third thread that counts down from 3 to 1 and wait for all of them with `.join()`.",
    },
    LicaoEn {
        id: "canais_mpsc",
        title: "17. Messaging Between Threads (`mpsc`)",
        summary: "Communication between threads by message passing, without manual locks.",
        explanation: "Instead of complex locks (mutexes) that can cause deadlocks, an `mpsc` channel (Multiple Producer, Single Consumer) lets threads send messages to each other cleanly.\nYou create a `(sender, receiver)` pair with `std::sync::mpsc::channel()`.\nThe sender sends data with `tx.send(data)` and the receiver reads with `rx.recv()` or by iterating directly over `rx`.",
        challenge: "Create a channel where one thread sends the squares of the numbers 1 to 5 and the main thread prints each one.",
    },
    LicaoEn {
        id: "smart_pointers_box",
        title: "18. Smart Pointers: Heap Allocation with `Box<T>`",
        summary: "Store data directly on the heap and build recursive structures such as linked lists.",
        explanation: "In Rust, most primitive types live on the stack (fast, with a fixed size known at compile time).\n`Box<T>` is the simplest smart pointer: it moves the value to the heap and keeps only an 8-byte pointer on the stack.\nIt is essential for:\n1. Structures whose size is not known at compile time (recursive ones such as trees and linked lists).\n2. Transferring ownership of large blocks of data without copying bytes in memory.",
        challenge: "Build a linked list with 4 numbers (100, 200, 300, 400) and print it.",
    },
    LicaoEn {
        id: "arquivos_e_io",
        title: "19. Files & the File System (`std::fs`)",
        summary: "Create, read and manage files and folders on disk with robust error handling.",
        explanation: "The `std::fs` module has everything you need to work with the operating system's file system.\nConvenient functions:\n• `fs::write(\"path.txt\", \"content\")`: creates or overwrites a file.\n• `fs::read_to_string(\"path.txt\")`: reads the whole file as text.\n• `fs::create_dir_all(\"folder/sub\")`: creates folders recursively.\nAll of them return `Result<T, std::io::Error>`, forcing you to handle missing permissions or files cleanly.",
        challenge: "Add one more line to the file with `tema=escuro` (theme=dark) and check that it is shown when the file is read.",
    },
    LicaoEn {
        id: "mini_projeto_cli_tarefas",
        title: "20. Mini-Project: CLI Task Manager",
        summary: "A complete command-line application with structs, enums, methods and table formatting.",
        explanation: "Congratulations on completing the Intermediate level of Rust!\nIn this final project we build a complete task manager (to-do list) in the terminal.\nWe use structs with `impl` methods, enums to represent each task's status, dynamic vectors and professional table formatting.\nYou can export this project as a complete Cargo project with the button above!",
        challenge: "Add a function that counts how many tasks are done and how many are still pending.",
    },
    LicaoEn {
        id: "erros_customizados_std",
        title: "21. Professional Error Handling (`std::error::Error`)",
        summary: "Create your own error types with an enum, Display and the std::error::Error trait.",
        explanation: "In professional projects, returning just a String in Result<T, E> loses crucial information about the failure.\nRust lets you create expressive error types with an `enum` and the `std::error::Error` trait.\nBy implementing `std::fmt::Display` and `std::error::Error`, your error can be propagated with the `?` operator, fit into the ecosystem and be inspected programmatically.\nIn the Cargo ecosystem, popular crates such as `thiserror` automate this implementation with derive macros, while `anyhow` makes generic errors easy in executable applications.",
        challenge: "Add a new error `ValorInvalido` (invalid amount) that rejects withdrawals of negative or zero amounts.",
    },
    LicaoEn {
        id: "arc_mutex_concorrencia",
        title: "22. Concurrent Shared State (`Arc<Mutex<T>>`)",
        summary: "Share and modify data across threads with safety guaranteed by the compiler.",
        explanation: "For several threads to read and change the same data in memory without corruption or data races, Rust combines two structures:\n1. `Arc<T>` (Atomic Reference Counting): allows multiple owners of the same pointer across threads.\n2. `Mutex<T>` (Mutual Exclusion): ensures only one thread at a time accesses the inner data, through a guard lock.\nIf a thread forgets to release the lock, Rust's RAII releases it automatically when the guard variable goes out of scope!",
        challenge: "Create a list `Arc<Mutex<Vec<String>>>` and have each thread add a different log message.",
    },
    LicaoEn {
        id: "rwlock_leitura_escrita",
        title: "23. Concurrent Optimization with `RwLock<T>`",
        summary: "Many simultaneous readers or one exclusive writer, for maximum performance.",
        explanation: "While a `Mutex` locks everything (even simultaneous reads), an `RwLock` (read-write lock) allows:\n• Many threads reading at the same time (`read()`).\n• Only one thread writing, with exclusive access (`write()`).\nThis is perfect for systems with many reads and few writes (e.g. server settings, caches and lookup tables).",
        challenge: "Observe the behavior by adding more reads after the writer's update.",
    },
    LicaoEn {
        id: "lifetimes_anotacoes",
        title: "24. Lifetime Annotations (`'a`)",
        summary: "How the compiler guarantees that no reference points to freed memory (dangling pointer).",
        explanation: "In Rust, every borrow (`&`) has a lifetime. Most of the time the compiler infers it on its own (lifetime elision).\nHowever, when a function takes two references and returns one of them, or when a struct holds references, the compiler needs to know which lifetime governs the result.\nThe `'a` syntax states a relationship: 'the returned reference will live at least as long as the shorter of the inputs'.",
        challenge: "Write a function `primeira_palavra<'a>(texto: &'a str) -> &'a str` (first word) that returns a slice up to the first space.",
    },
    LicaoEn {
        id: "macros_declarativas",
        title: "25. Metaprogramming with Macros (`macro_rules!`)",
        summary: "Create your own syntax and remove code repetition with declarative macros.",
        explanation: "Rust macros are not simple text substitutions like in C (`#define`). They work on the abstract syntax tree (AST) and are hygienic.\nWith `macro_rules!` you can build constructs that take a variable number of arguments, build maps dynamically or implement tests cleanly.",
        challenge: "Write a macro `somar!(x, y, z)` (sum) that takes any number of values and returns their total.",
    },
    LicaoEn {
        id: "iteradores_avancados_zero_cost",
        title: "26. Advanced Iterators & Zero-Cost Abstraction",
        summary: "Build processing pipelines as fast as hand-written C loops and implement the Iterator trait.",
        explanation: "In Rust, iterators are lazy: nothing is processed until you consume them with methods such as `collect`, `sum` or `for`.\nThe compiler applies aggressive optimizations (unrolling, SIMD vectorization and bounds-check elimination), making functional iterators as fast as, or faster than, manual `for` loops.\nYou can also implement the `Iterator` trait to create infinite data streams or on-demand generators.",
        challenge: "Create an iterator `ContadorRegressivo` (countdown) that counts from N down to 1 and then returns `None`.",
    },
    LicaoEn {
        id: "padrao_typestate",
        title: "27. The Typestate Pattern (Compile-Time Safety)",
        summary: "Model business rules in the type system so that invalid states cannot compile.",
        explanation: "The Typestate pattern uses Rust's type system to guarantee that certain actions can only run when the object is in the right state.\nFor example: a draft e-mail cannot be sent before it has a recipient; an order cannot be shipped before it is paid.\nInstead of runtime checks with `if`, the compiler itself rejects the code if the order is wrong!",
        challenge: "Add an `Enviado` (sent) state returned by the `enviar` method to record the sending timestamp.",
    },
    LicaoEn {
        id: "interoperabilidade_c_ffi",
        title: "28. Interoperability with C (FFI & `extern \"C\"`)",
        summary: "Call existing C libraries and export high-speed Rust functions.",
        explanation: "Rust has excellent binary compatibility (ABI) with C.\nWith `extern \"C\"` blocks you can call functions from the C standard library or native operating system libraries (such as `puts`, `abs`, `sqrt`).\nAnd with `#[no_mangle] pub extern \"C\" fn ...` you can compile Rust libraries and call them from Python, Node.js, C# or C++ with no performance loss!",
        challenge: "Write a safe wrapper around an external C call.",
    },
    LicaoEn {
        id: "unsafe_ponteiros_brutos",
        title: "29. Unsafe Rust & Raw Pointers (`*const`, `*mut`)",
        summary: "Understand when and how to use unsafe Rust responsibly and under strict control.",
        explanation: "In more than 99% of Rust code, the compiler guarantees complete safety. However, to build fundamental structures (such as `Vec`, `std::sync` or hardware drivers), Rust provides the `unsafe` superpower.\nInside an `unsafe` block you can:\n• Dereference raw pointers (`*const T` and `*mut T`).\n• Call unsafe or FFI functions.\n• Access union fields.\nRustaceans' golden rule: always wrap unsafe blocks in safe APIs (safe abstractions) so that users of the library never need to write unsafe!",
        challenge: "Write a safe function `swap_valores(a: &mut i32, b: &mut i32)` that uses pointers to swap two values.",
    },
    LicaoEn {
        id: "mini_projeto_lru_cache",
        title: "30. Mini-Project: Thread-Safe Concurrent LRU Cache",
        summary: "A high-performance thread-safe LRU (Least Recently Used) cache with HashMap and VecDeque.",
        explanation: "Congratulations on reaching lesson 30 of the RRS!\nIn this advanced project we build a complete thread-safe LRU (Least Recently Used) cache.\nIt stores key-value pairs up to a maximum capacity. When the capacity is exceeded, the least recently used item is discarded automatically.\nThe cache is protected by `Arc<Mutex<...>>` so that multiple threads can read and write concurrently.\nYou can export it as a complete Cargo project with the button above!",
        challenge: "Add a method `limpar(&mut self)` (clear) and a hits/misses metric for cache statistics.",
    },
];

pub static LIBS: &[LibEn] = &[
    LibEn {
        id: "std_hashmap",
        summary: "Key-value hash table with average O(1) complexity and protection against HashDoS attacks.",
        description: "`HashMap<K, V>` stores key-value pairs using a hash function (the cryptographically strong SipHash 1-3 hasher by default).\nIt is the ideal data structure for counters, in-memory caches, indexes and fast lookups.\nKeys must implement the `Eq` and `Hash` traits.",
    },
    LibEn {
        id: "std_btreemap",
        summary: "Ordered map based on a B-Tree with O(log n) lookup, insertion and removal.",
        description: "Unlike `HashMap`, `BTreeMap<K, V>` keeps all keys sorted according to the `Ord` trait.\nIt is ideal when you need to iterate over keys in ascending order, search by value ranges (`.range()`), or when you prefer compact, predictable memory use without scattered buckets.",
    },
    LibEn {
        id: "std_vecdeque",
        summary: "Double-ended queue based on a ring buffer with O(1) insertion and removal at both ends.",
        description: "`VecDeque<T>` is perfect for queues (FIFO), stacks (LIFO), circular buffers and async task queues.\nInserting or removing items at the front (`.push_front()`, `.pop_front()`) or at the back (`.push_back()`, `.pop_back()`) costs only amortized O(1), unlike a plain `Vec`, which would have to shift every element.",
    },
    LibEn {
        id: "std_binary_heap",
        summary: "Max-heap priority queue that returns the largest element in O(1).",
        description: "`BinaryHeap<T>` arranges its elements so that the largest item (according to `Ord`) is always on top.\nIt is widely used in game development (ordering events by time, A* pathfinding) and in scheduling priority tasks.",
    },
    LibEn {
        id: "std_sync_arc_mutex",
        summary: "Shared atomic pointer (Arc) with a safe mutual-exclusion lock (Mutex).",
        description: "The `Arc<Mutex<T>>` combination is Rust's canonical way to share mutable data between threads safely, with no risk of corruption or data races.\n`Arc` (Atomically Reference Counted) manages an atomic reference count on the heap.\n`Mutex` ensures only one thread accesses the inner data at a time. In Rust, the Mutex holds the data inside itself and unlocks automatically when the guard goes out of scope (Drop)!",
    },
    LibEn {
        id: "std_sync_rwlock",
        summary: "Read-write lock: many threads reading at once, or exactly one writing.",
        description: "`RwLock<T>` (reader-writer lock) maximizes throughput where reads are much more frequent than writes (for example, an in-memory game catalog or a list of settings).\nIt allows any number of concurrent readers (`.read()`) but requires exclusive access for writing (`.write()`).",
    },
    LibEn {
        id: "std_sync_mpsc",
        summary: "Messaging channels: multi-producer, single-consumer message passing between threads.",
        description: "Implements Rust's concurrency motto: 'Do not communicate by sharing memory; share memory by communicating'.\nYou can clone many senders (`Sender`) that dispatch data from worker threads to a single central receiver (`Receiver`).",
    },
    LibEn {
        id: "std_fs",
        summary: "Complete file system operations: read, write, create directories, rename and delete.",
        description: "The `std::fs` module provides the native, safe API for working with files on disk.\nIt includes handy shortcuts such as `fs::read_to_string` and `fs::write`, plus the `File` struct with `OpenOptions` for fine control over permissions, appending and exclusive creation.",
    },
    LibEn {
        id: "std_io",
        summary: "Core I/O abstractions: the Read and Write traits, optimized buffers and system streams.",
        description: "The `std::io` module defines the central traits `Read`, `Write` and `Seek`.\n`BufReader` and `BufWriter` add in-memory buffers (usually 8 KB), turning hundreds of slow operating system calls (syscalls) into a single block read or write.",
    },
    LibEn {
        id: "std_net",
        summary: "Synchronous TCP and UDP networking with full control over connections and addressing.",
        description: "Provides native low-level connectivity through sockets:\n`TcpListener` for servers that accept incoming connections;\n`TcpStream` for reliable TCP clients exchanging bytes;\n`UdpSocket` for fast, unacknowledged datagrams (widely used in games and streaming).",
    },
    LibEn {
        id: "std_process",
        summary: "Safe execution of programs and system utilities with control over arguments, pipes and output.",
        description: "The `Command` builder creates and manages operating system subprocesses.\nIt lets you redirect input/output (`Stdio::piped()`) and set environment variables and working directories, avoiding the classic command-injection flaws of languages that call through a shell.",
    },
    LibEn {
        id: "std_env",
        summary: "Inspect the runtime environment: environment variables, CLI arguments and the current directory.",
        description: "Provides functions to read command-line arguments (`env::args()`), read and set environment variables (`env::var()`), find the temporary folder (`env::temp_dir()`) and the current executable (`env::current_exe()`).",
    },
    LibEn {
        id: "std_path",
        summary: "Platform-independent handling of file and folder paths on Windows and Linux.",
        description: "`Path` (a borrowed slice) and `PathBuf` (an owned path on the heap) represent file paths safely, handling forward slashes (`/`) and backslashes (`\\`), extensions, drive prefixes and relative/absolute paths automatically.",
    },
    LibEn {
        id: "std_time",
        summary: "High-precision monotonic time measurement (benchmarks and profiling) and durations.",
        description: "`Instant` measures elapsed time from a monotonic clock guaranteed by the processor that never goes backwards (immune to time-zone changes or NTP synchronization).\nIdeal for speed benchmarks, frame-rate (FPS) calculations and network timeouts.",
    },
    LibEn {
        id: "crate_serde",
        summary: "The industry standard for very fast data serialization and deserialization with zero-cost abstraction.",
        description: "`serde` turns Rust structs and enums into JSON, YAML, TOML, Bincode and MessagePack with a simple `#[derive(Serialize, Deserialize)]` annotation.\nIt uses compile-time code generation to produce parsing code that goes straight to machine code, with no runtime reflection.",
    },
    LibEn {
        id: "crate_tokio",
        summary: "Asynchronous runtime for Rust with a very high-performance multithreaded event loop, timers and channels.",
        description: "Tokio is the foundation of the async ecosystem in Rust.\nIt provides a work-stealing async task executor, non-blocking async I/O for sockets and files, synchronization primitives (`tokio::sync::Mutex`) and async timers (`tokio::time::sleep`).",
    },
    LibEn {
        id: "crate_reqwest",
        summary: "Ergonomic, safe and modern HTTP and HTTPS client with JSON, streaming and native TLS support.",
        description: "`reqwest` simplifies REST API requests, file downloads and web calls, with automatic timeouts, reusable connection pools, custom headers and proxies.",
    },
    LibEn {
        id: "crate_anyhow",
        summary: "Idiomatic error management: `anyhow` for applications and `thiserror` for libraries.",
        description: "`anyhow::Result<T>` lets you return any error that implements `std::error::Error` using the `?` operator.\nYou can add context with `.with_context(|| \"explanatory message\")`, making it easier to trace the root cause of disk, network or parsing failures.",
    },
    LibEn {
        id: "crate_clap",
        summary: "Builder for professional command-line interfaces (CLI) with automatic flag parsing and help.",
        description: "`clap` generates colored help menus, subcommands, argument validation and terminal autocompletion from declarative structs with `#[derive(Parser)]`.",
    },
    LibEn {
        id: "crate_rayon",
        summary: "Data parallelism for collections and iterators, with automatic load splitting across CPU threads.",
        description: "With `rayon`, just replace `.iter()` with `.par_iter()` and any loop over vectors is computed in parallel on all the physical cores of your CPU automatically, with work-stealing!",
    },
    LibEn {
        id: "crate_rand",
        summary: "Fast and cryptographically secure pseudo-random number generation.",
        description: "The `rand` crate provides random generators, picking elements from vectors (`.choose()`), shuffling (`.shuffle()`) and statistical distributions.",
    },
    LibEn {
        id: "std_hashset",
        summary: "In-memory set of unique elements with O(1) membership tests and union and intersection operations.",
        description: "`HashSet<T>` implements a mathematical set without duplicates, based on a hash table.\nIdeal for instant data deduplication, presence checks and fast membership tests (`.contains()`).",
    },
    LibEn {
        id: "std_btreeset",
        summary: "Ordered set based on a B-Tree with guaranteed ascending iteration and range queries.",
        description: "`BTreeSet<T>` stores unique elements and keeps them always sorted in a B-tree.\nIt supports range queries (`.range()`) and makes it easy to get the smallest or largest element.",
    },
    LibEn {
        id: "std_atomic",
        summary: "Lock-free atomic primitives using hardware instructions for counters and flags shared between threads.",
        description: "Atomic types provide lock-free synchronization through direct CPU instructions (such as CMPXCHG).\nIdeal for global statistics counters, shutdown flags (`AtomicBool`) and metrics without the overhead of a Mutex.",
    },
    LibEn {
        id: "std_once_lock",
        summary: "Safe, thread-safe lazy initialization of static values with zero cost once initialized.",
        description: "`OnceLock<T>` (stabilized in Rust 1.70+) is the language's native solution for lazy initialization and safe global variables.\nIt guarantees the value is computed exactly once, even under heavy contention from many threads.",
    },
    LibEn {
        id: "std_cell",
        summary: "Single-threaded interior mutability: borrow rules checked at runtime instead of compile time.",
        description: "`RefCell<T>` lets you mutate data even when the outer reference is immutable (`&self`).\nRust's borrowing rules (only 1 mutable or N immutable) are checked at runtime (`.borrow()` and `.borrow_mut()`).",
    },
    LibEn {
        id: "std_mem",
        summary: "Advanced handling of memory layout, struct sizes and swapping values without copying.",
        description: "The `std::mem` module offers fundamental utilities to inspect memory at a low level (`size_of`, `align_of`) and to move values out of mutable references (`replace`, `take`, `swap`) in a 100% safe way.",
    },
    LibEn {
        id: "std_net_tcplistener",
        summary: "Native synchronous TCP socket server for listening on network ports and accepting connections.",
        description: "`TcpListener` binds to a local port (such as `127.0.0.1:8080`) and accepts TCP client streams (`TcpStream`).\nIt is the native foundation on which HTTP servers, proxies and network protocols are built in Rust.",
    },
    LibEn {
        id: "std_net_udp",
        summary: "Fast connectionless UDP datagram communication for multiplayer games, DNS and streaming.",
        description: "UDP is connectionless and has no delivery guarantee, which gives it ultra-low latency.\nRust's native `UdpSocket` is perfect for multiplayer game protocols, IoT telemetry and DNS resolution.",
    },
    LibEn {
        id: "crate_axum",
        summary: "Modern, ergonomic web framework built by the Tokio team, with typed request extraction.",
        description: "Axum is the favorite web framework in today's Rust ecosystem.\nBuilt on Tokio and Tower, it offers fast routing, modular middleware and declarative parameter extraction through types (`Json<T>`, `Path<T>`, `Query<T>`).",
    },
    LibEn {
        id: "crate_sqlx",
        summary: "100% Rust async SQL driver that checks query syntax and types at compile time.",
        description: "SQLx lets you write plain SQL with compile-time checking, without a heavy ORM.\nAt build time it guarantees that your tables, columns and SQL types match your Rust structs exactly through the `query_as!` macro. Supports PostgreSQL, MySQL and SQLite.",
    },
    LibEn {
        id: "crate_rusqlite",
        summary: "Ergonomic, safe bindings for embedded SQLite, the industry standard for desktop and local applications.",
        description: "`rusqlite` is the standard library for using SQLite locally in Rust applications (it is the one the RRS itself uses).\nIt provides ACID transactions, cached prepared statements and flexible column mapping.",
    },
    LibEn {
        id: "crate_bevy",
        summary: "Modern Rust game engine based on Entity-Component-System (ECS) and parallel rendering.",
        description: "Bevy is the most popular game engine in the Rust ecosystem.\nIt uses a purely data-oriented architecture (ECS) with automatic CPU parallelism and a modern 2D and 3D rendering pipeline.",
    },
    LibEn {
        id: "crate_wgpu",
        summary: "Portable, very high-performance graphics API over Vulkan, DirectX 12, Metal and native WebGPU.",
        description: "`wgpu` is the Rust implementation of the W3C WebGPU standard.\nIt lets you program modern shader and compute (GPGPU) pipelines that run on Windows, Linux, macOS and the Web without changing the source code.",
    },
    LibEn {
        id: "crate_regex",
        summary: "Regular expressions with linear O(n) time and a mathematical guarantee against ReDoS attacks.",
        description: "The official `regex` crate compiles regular expressions into finite automata (DFA/NFA).\nUnlike backtracking engines (such as PCRE or Python's), it guarantees that matching time grows strictly in proportion to the size of the text.",
    },
    LibEn {
        id: "crate_sha2",
        summary: "Secure cryptographic hash functions of the SHA-2 family (SHA-256 and SHA-512) with hardware acceleration.",
        description: "The `sha2` crate implements cryptographic hashing with native support for CPU instructions (Intel SHA Extensions / ARMv8 Crypto).\nIt is the standard used for binary integrity checks, release authentication and blockchains.",
    },
    LibEn {
        id: "crate_indicatif",
        summary: "Progress bars and animated spinners for command-line tools, with time estimates.",
        description: "`indicatif` provides visually elegant progress bars in the terminal with byte formatting (`12.5 MB / 100 MB`), ETA and parallel counters.",
    },
    LibEn {
        id: "crate_colored",
        summary: "Terminal text coloring and styling with a fluent syntax and Windows 10/11 ANSI support.",
        description: "Adds colors, bold, underline and backgrounds to the terminal with simple calls such as `'Text'.green().bold()`.",
    },
    LibEn {
        id: "crate_tempfile",
        summary: "Creation and automatic cleanup of temporary files and folders, protected against name collisions.",
        description: "`tempfile` manages files in the system's `%TEMP%` folder that are deleted automatically when they go out of scope (RAII through the `Drop` trait).",
    },
    LibEn {
        id: "crate_toml",
        summary: "Parser and serializer for TOML, the official configuration file format in Rust.",
        description: "Used by Cargo itself for `Cargo.toml`. It loads and saves human-readable settings with validation through `serde`.",
    },
    LibEn {
        id: "crate_bincode",
        summary: "Very fast, compact binary encoder and decoder for inter-process communication or save files.",
        description: "Unlike JSON or XML, `bincode` writes structs in a direct binary form.\nIt produces minimal files with no text overhead, at serialization speeds in the order of gigabytes per second.",
    },
    LibEn {
        id: "crate_sysinfo",
        summary: "Cross-platform hardware monitoring: per-core CPU usage, RAM/swap, disks and processes.",
        description: "`sysinfo` lets you inspect the computer's resources in real time.\nIdeal for system diagnostics, monitoring dashboards and machine optimization tools.",
    },
    LibEn {
        id: "crate_parking_lot",
        summary: "Compact and significantly faster implementations of Mutex, RwLock and Condvar than the standard library's.",
        description: "`parking_lot` replaces the std synchronization primitives with versions that take only 1 byte per lock, do not suffer from poisoning, and offer timeouts and reentrant locks.",
    },
    LibEn {
        id: "crate_tower",
        summary: "Modular client/server service abstraction with timeout, rate-limit and retry middleware.",
        description: "`tower` standardizes reusable components for networking and HTTP/gRPC clients.\nIt lets you chain authentication, rate-limiting, tracing and fallback middleware in a fully composable way.",
    },
    LibEn {
        id: "crate_flume",
        summary: "Very fast MPMC (multi-producer, multi-consumer) channels that work with both sync and async code.",
        description: "`flume` is a safe, extremely fast channel that connects synchronous and asynchronous tasks (Tokio/async-std) with no overhead.",
    },
    LibEn {
        id: "crate_dialoguer",
        summary: "Interactive terminal prompts: questions, arrow-key menu selection, confirmations and passwords.",
        description: "`dialoguer` makes CLIs interactive and user-friendly, like professional installers.\nIt lets users pick options from interactive lists, answer [y/N] confirmations and type passwords with hidden characters.",
    },
    LibEn {
        id: "crate_dotenvy",
        summary: "Safe, ergonomic loading of environment variables from .env files when the application starts.",
        description: "`dotenvy` is the modern, audited continuation of the classic `dotenv`, making it easy to load local development settings into `std::env`.",
    },
    LibEn {
        id: "crate_crossterm",
        summary: "Advanced cross-platform terminal control (Windows and Unix): raw mode, cursor control and events.",
        description: "`crossterm` is the engine behind modern TUI tools such as Ratatui and Yazi.\nIt reads keys in real time without waiting for Enter, moves the cursor to any (x, y) position and draws complete interfaces.",
    },
    LibEn {
        id: "crate_walkdir",
        summary: "High-performance recursive traversal of folders in the file system, with filters.",
        description: "`walkdir` iterates over directories recursively and efficiently, handling symbolic links and permission errors gracefully.",
    },
    LibEn {
        id: "crate_csv",
        summary: "Streaming processing of tabular CSV files at extreme speed, with Serde support.",
        description: "Written by the author of `ripgrep`, the `csv` crate processes gigabytes of data without running out of RAM.\nIt converts CSV rows into typed Rust structs automatically and generates reports without unnecessary copies.",
    },
    LibEn {
        id: "crate_uuid",
        summary: "Generation and validation of universally unique identifiers (random v4 and time-based v7 UUIDs).",
        description: "`uuid` is the standard for unique identifiers in the Rust ecosystem, essential for database primary keys and sessions.",
    },
    LibEn {
        id: "crate_futures",
        summary: "Core async abstractions and utilities: Stream, Sink, join!, try_join! and FuturesUnordered.",
        description: "`futures` is the foundational library that defines the core traits of Rust's async ecosystem.\nIt provides functional combinators for futures and streams, letting you run dozens of tasks concurrently with `FuturesUnordered`.",
    },
    LibEn {
        id: "crate_hex",
        summary: "Very fast hexadecimal encoding and decoding of byte sequences and hashes.",
        description: "`hex` converts binary buffers to readable hexadecimal and back.\nIt has vectorized optimizations to process millions of hashes per second with minimal CPU use.",
    },
    LibEn {
        id: "crate_dashmap",
        summary: "High-performance concurrent HashMap based on multiple shards to avoid lock contention.",
        description: "`dashmap` offers an API similar to `std::collections::HashMap`, but designed for simultaneous access by hundreds of threads.\nIt removes the bottleneck of a global `Mutex` or `RwLock` by splitting keys into independent shards.",
    },
    LibEn {
        id: "crate_crossbeam",
        summary: "Advanced concurrency toolkit: mpmc channels, scoped threads and lock-free structures.",
        description: "`crossbeam` is the foundation for complex parallel systems in Rust.\nIt provides scoped threads (threads that safely borrow variables from the stack), low-latency multi-producer multi-consumer channels and atomic collections.",
    },
    LibEn {
        id: "crate_itertools",
        summary: "More than 100 extra adapters and helper methods to enrich Rust's iterators.",
        description: "`itertools` extends the standard library with expressive features such as `.unique()`, `.sorted()`, `.group_by()`, `.combinations()` and `.join()`.\nIt lets you write complex processing in an elegant functional style with zero-cost abstractions.",
    },
    LibEn {
        id: "crate_image",
        summary: "Pure-Rust image processing: loading, resizing and saving PNG, JPEG, WebP and GIF.",
        description: "`image` is the de facto standard for image manipulation and texture loading in Rust.\nIt offers typed pixel buffers (`RgbaImage`, `RgbImage`), format conversion and high-quality resampling algorithms without depending on C/C++.",
    },
    LibEn {
        id: "crate_rodio",
        summary: "Cross-platform pure-Rust playback of audio, soundtracks and effects (MP3, WAV, OGG, FLAC).",
        description: "`rodio` simplifies sound playback in games, notification tools and media players.\nBuilt on CPAL, it manages audio output on Windows, Linux and macOS with volume control, independent channels and spatial effects.",
    },
    LibEn {
        id: "crate_thiserror",
        summary: "Industry-standard derive macro for implementing expressive custom error types with no effort.",
        description: "`thiserror` removes the boilerplate of implementing `std::fmt::Display` and `std::error::Error`.\nYou format messages with `#[error(\"...\")]` annotations, chain error sources with `#[from]` and keep errors typed and clean.",
    },
    LibEn {
        id: "crate_tracing",
        summary: "Structured instrumentation, async spans and telemetry for production diagnostics.",
        description: "Maintained by the Tokio team, `tracing` is the modern successor of the `log` crate.\nDesigned specifically for async code, it ties events to contextual spans so you can follow whole requests across many tasks and threads.",
    },
    LibEn {
        id: "crate_ratatui",
        summary: "Modern framework for building rich terminal user interfaces (TUI) with widgets and responsive layout.",
        description: "The spiritual successor and actively maintained fork of tui-rs. Ratatui lets you draw dashboards, file explorers and interactive tools in the terminal, with truecolor, mouse support, flexible layouts and native crossterm integration.",
    },
    LibEn {
        id: "crate_hyper",
        summary: "Robust, high-performance async HTTP/1.1 and HTTP/2 library that powers much of the Rust web.",
        description: "The foundational pure-Rust HTTP implementation, maintained by the Tokio team. It is the underlying engine of higher-level frameworks such as Axum and Reqwest, giving precise control over connections, headers, HTTP/2 multiplexing and buffer streaming.",
    },
    LibEn {
        id: "crate_tonic",
        summary: "Native gRPC implementation over HTTP/2 with automatic code generation from Protocol Buffers.",
        description: "Built on Tokio, Prost and Hyper, Tonic provides complete production-grade gRPC support.\nIt supports unary calls, client streaming, server streaming, bidirectional streaming and TLS.",
    },
    LibEn {
        id: "crate_diesel",
        summary: "ORM and query builder that catches errors at compile time, for Postgres, MySQL and SQLite.",
        description: "Diesel removes common SQL mistakes by guaranteeing at compile time that your queries are syntactically valid and match your database types. It generates safe migrations and code with zero-cost abstraction.",
    },
    LibEn {
        id: "crate_sea_orm",
        summary: "100% async, dynamic relational ORM built on SQLx for microservice architectures.",
        description: "Designed from the start for async Rust (Tokio and async-std). It offers elegant static typing for entities, 1-to-N and N-to-N relationships, built-in pagination and fluent migrations, with Postgres, MySQL and SQLite support.",
    },
    LibEn {
        id: "crate_polars",
        summary: "Very fast DataFrame library with vectorized execution and a lazy query engine on Apache Arrow.",
        description: "Written from scratch in Rust, Polars is one of the fastest analytics tools in the world.\nIt provides a Pandas/R-style DataFrame API, but with automatic multithreaded parallelism through Rayon and a lazy plan optimizer.",
    },
    LibEn {
        id: "crate_ndarray",
        summary: "N-dimensional arrays with linear algebra, dimensional slicing and NumPy-style numeric computing.",
        description: "The scientific backbone of Rust. It provides generic Array1, Array2 and ArrayD types with efficient slicing, broadcasting, element-wise operations and optional BLAS/LAPACK acceleration.",
    },
    LibEn {
        id: "crate_candle_core",
        summary: "Minimalist Machine Learning and Deep Learning framework from Hugging Face, focused on inference and lightness.",
        description: "Created by Hugging Face to run modern AI models (Llama, Whisper, Stable Diffusion, etc.) with low memory use and without the weight of PyTorch/libtorch. Supports CUDA, Metal and CPU acceleration with AVX/NEON.",
    },
    LibEn {
        id: "crate_rustls",
        summary: "Modern TLS (Transport Layer Security) library, secure by design and written entirely in pure Rust.",
        description: "A modern alternative immune to the memory vulnerabilities common in OpenSSL. Supports TLS 1.2 and TLS 1.3, fast cryptography with ring or aws-lc-rs, and is used by large projects such as curl, Caddy and Linkerd.",
    },
    LibEn {
        id: "crate_ring",
        summary: "Security-focused cryptographic operations: fast primitives (AES, ChaCha20, SHA, Ed25519) in constant time.",
        description: "An implementation focused on public-key cryptography, symmetric encryption and digital signatures, with proven resistance to timing attacks (constant-time execution). A cryptographic core of the ecosystem.",
    },
    LibEn {
        id: "crate_nom",
        summary: "Allocation-free parser combinator framework, ideal for parsing binary protocols and text.",
        description: "Nom is the gold standard for writing parsers in Rust without copying data in memory (zero-copy parsing).\nIt lets you compose small parsers into complete grammars in a readable way and with maximum performance.",
    },
    LibEn {
        id: "crate_syn",
        summary: "Complete Rust syntax parser for code analysis and for building robust procedural macros.",
        description: "It parses Rust code and turns it into a typed Abstract Syntax Tree (AST). It is the fundamental crate on which practically all derive and attribute macros of the Rust ecosystem (such as Serde and Clap) are built.",
    },
    LibEn {
        id: "crate_quote",
        summary: "Idiomatic quasi-quoting for clean generation of Rust tokens in procedural macros.",
        description: "The direct companion of `syn`. It lets you write Rust code directly inside the quote! { ... } macro, interpolating AST variables and types intuitively and turning data structures into tokens the compiler accepts.",
    },
    LibEn {
        id: "crate_notify",
        summary: "Real-time monitoring of file system events with native cross-platform support.",
        description: "Notifies your application whenever files or folders are created, modified, renamed or deleted. It uses the most efficient event APIs of each OS (ReadDirectoryChangesW on Windows, inotify on Linux, FSEvents on macOS).",
    },
    LibEn {
        id: "crate_criterion",
        summary: "Statistically rigorous microbenchmarking, with performance regression detection and detailed charts.",
        description: "Rust's most advanced benchmarking tool. It isolates operating system noise with rigorous statistical sampling (confidence intervals, Student's t-test) and detects variations of a few nanoseconds between runs.",
    },
    LibEn {
        id: "crate_mockall",
        summary: "Complete framework for creating mocks and stubs in unit tests, for traits and structs.",
        description: "It isolates external dependencies such as network connections, databases or clocks in automated tests. It generates fake implementations with #[automock] so you can set expectations, return values and call counts.",
    },
    LibEn {
        id: "crate_proptest",
        summary: "Property-based testing with automatic shrinking of failing cases (a modern QuickCheck).",
        description: "Instead of testing a few hand-written examples, you define invariant logical properties and it generates thousands of random inputs trying to break your code. When it finds a bug, it shrinks the input down to the smallest possible counterexample.",
    },
    LibEn {
        id: "crate_zeroize",
        summary: "Safe, guaranteed wiping of secrets in memory despite aggressive compiler optimizations.",
        description: "Modern compilers often drop instructions that clear memory buffers if the variable is not used afterwards. zeroize uses memory barriers and volatile writes to guarantee that passwords, cryptographic keys and tokens are erased from RAM.",
    },
    LibEn {
        id: "crate_semver",
        summary: "Parsing, validating and comparing versions following the official Semantic Versioning 2.0.0 rules.",
        description: "The same engine Cargo uses to manage compatibility between package versions. It parses version numbers (major, minor, patch, pre-release) and evaluates constraint operators such as ^1.2, ~2.0 and >=1.0, <2.0.",
    },
    LibEn {
        id: "crate_env_logger",
        summary: "Logger configured through environment variables (RUST_LOG), ideal for development and CLI tools.",
        description: "A simple and very popular implementation for the log crate. It lets you enable and filter debug or trace output for specific modules at runtime just by setting RUST_LOG=info or RUST_LOG=my_crate=debug.",
    },
    LibEn {
        id: "std_string",
        summary: "UTF-8 text: String owns and grows; &str borrows a piece of text.",
        description: "`String` stores UTF-8 text on the heap and can grow; `&str` is a (borrowed) slice of text, like the literals \"this one\".\nBecause each character can take 1 to 4 bytes, Rust does not let you index `s[0]`: use `.chars()`, `.char_indices()` or slices at valid boundaries.\nPrefer taking `&str` in parameters (it accepts both String and literals) and returning `String` when you create new text.",
    },
    LibEn {
        id: "std_fmt",
        summary: "How println!/format! format values: alignment, decimal places, and your own Debug and Display.",
        description: "The `format!`, `println!` and `write!` macros use the `std::fmt` mini-language: `{}` calls `Display`, `{:?}` calls `Debug`, `{:#?}` pretty-prints.\nInside the braces you can control width, alignment, fill, sign, decimal places and number base.\nImplement `fmt::Display` for your types so they look good to the user.",
    },
    LibEn {
        id: "std_iter",
        summary: "The Iterator trait and its adapters: map, filter, fold, zip, chain, take_while, windows and friends.",
        description: "Almost every Rust collection becomes an iterator with `.iter()`, `.iter_mut()` or `.into_iter()`.\nAdapters such as `map` and `filter` are lazy: nothing runs until a consumer (`collect`, `sum`, `count`, `for`).\nThe compiler optimizes iterator chains as well as a hand-written loop. You can also write your own by implementing `next()`.",
    },
    LibEn {
        id: "std_option_result",
        summary: "Values that may be missing (Option) and operations that may fail (Result), with no null and no exceptions.",
        description: "`Option<T>` is `Some(value)` or `None`; `Result<T, E>` is `Ok(value)` or `Err(error)`. The compiler forces you to handle both cases.\nThe `?` operator returns the error (or the None) to the caller, keeping the happy path clean.\nCombinators such as `map`, `and_then`, `unwrap_or`, `ok_or` and `filter` avoid nested `match` expressions. Use `unwrap()` only in prototypes and tests.",
    },
    LibEn {
        id: "std_traits_comuns",
        summary: "The traits almost every type implements, usually with #[derive], and the From/Into conversions.",
        description: "With `#[derive(...)]` the compiler writes the implementation for you: `Debug` (print with {:?}), `Clone`/`Copy` (copy), `PartialEq`/`Eq` (==), `PartialOrd`/`Ord` (sorting), `Hash` (HashMap keys) and `Default` (default value).\n`From`/`Into` standardize conversions between types; implement `From<A> for B` and you get `a.into()` for free.\n`AsRef`, `Deref` and `Display` complete the kit of most-used traits.",
    },
    LibEn {
        id: "std_generics",
        summary: "Code that works for many types (with trait bounds) and lifetime annotations for references.",
        description: "Generic functions and structs (`fn largest<T: PartialOrd>(..)`) are compiled once for each type used: zero runtime cost.\nTrait bounds (`T: Display + Clone`, or `where`) say what the type must be able to do. `impl Trait` simplifies parameters and return types.\nLifetimes (`'a`) tie the validity of references together: they tell the compiler the result lives as long as the input.",
    },
    LibEn {
        id: "std_closures",
        summary: "Anonymous functions that capture variables from their environment, passed as parameters or stored in structs.",
        description: "A closure `|x| x + 1` can read (`Fn`), modify (`FnMut`) or consume (`FnOnce`) the variables it captures. The compiler picks on its own.\n`move` makes the closure take ownership of the variables, essential for sending it to another thread.\nTo store different closures in a list use `Box<dyn Fn(..)>`; to accept one, `impl Fn(..)` or a generic `F: Fn(..)`.",
    },
    LibEn {
        id: "std_rc",
        summary: "Several owners of the same value on one thread (reference counting), with Weak to avoid cycles.",
        description: "`Rc<T>` lets several parts of the program share the same data; it is freed when the last `Rc` goes away.\nCombine it with `RefCell<T>` to be able to change the shared value (the borrowing rules are then checked at runtime).\n`Weak<T>` points without owning: ideal for \"upward\" references (child → parent) without creating cycles that leak memory. For several threads use `Arc`.",
    },
    LibEn {
        id: "std_borrow_cow",
        summary: "\"Clone on write\": borrows when it can and copies only when the data must change.",
        description: "`Cow<'a, str>` can be `Borrowed(&str)` or `Owned(String)`. Functions that sometimes need to change the text and sometimes don't can return `Cow` and avoid unnecessary allocations.\n`.to_mut()` takes ownership only when a change is needed; `.into_owned()` hands over an owned value.\nWidely used in parsers, text normalization and APIs such as `String::from_utf8_lossy`.",
    },
    LibEn {
        id: "std_ops",
        summary: "Make +, -, *, [], += and unary - work with your own types by implementing Add, Mul, Index...",
        description: "Each operator is a trait: `a + b` calls `Add::add(a, b)`, `v[i]` calls `Index::index`, `a += b` calls `AddAssign`.\nImplementing these traits makes mathematical types (vectors, fractions, money) natural to use.\n`Deref`, `Drop`, `Range` and `Fn` also live in `std::ops`.",
    },
    LibEn {
        id: "std_error",
        summary: "How to create your own error types, chain the cause and use Box<dyn Error> with the ? operator.",
        description: "An error in Rust is any type that implements `Debug + Display + Error`. With `source()` you link the error to its original cause.\n`Box<dyn Error>` accepts any error: great for `main` and prototypes. In libraries, prefer an `enum` with the possible variants (the `thiserror` crate generates the boilerplate).\n`From` lets `?` convert library errors into your type automatically.",
    },
    LibEn {
        id: "std_thread",
        summary: "Spawning threads, waiting for the result with join, scoped threads that borrow variables, and thread names.",
        description: "`thread::spawn` creates an operating system thread and returns a `JoinHandle` to collect the result.\n`thread::scope` (since Rust 1.63) lets threads use references to the stack, because the scope only ends after all of them finish.\n`available_parallelism()` tells you how many cores to use and `Builder` sets the name and stack size of threads.",
    },
    LibEn {
        id: "std_sync_condvar_barrier",
        summary: "Make threads wait for a signal (Condvar) or meet at a point before continuing (Barrier).",
        description: "`Condvar` goes with a `Mutex`: a thread sleeps in `wait_while` until another changes the state and calls `notify_one`/`notify_all`. It uses no CPU while waiting.\n`Barrier::new(n)` makes `n` threads stop at `wait()` until all of them arrive; useful in step-by-step simulations.\nFor simple work queues, channels (`mpsc`) are usually easier.",
    },
    LibEn {
        id: "std_char",
        summary: "The char type (a 4-byte Unicode code point): classify, convert and walk through accented letters and emojis.",
        description: "In Rust a `char` is any Unicode character ('a', 'ç', 'λ', '🦀') and always takes 4 bytes; inside a `String` it uses 1 to 4 bytes (UTF-8).\nMethods such as `is_alphabetic`, `is_numeric`, `to_digit` and `to_uppercase` work with any language.\nFor \"letters as the user sees them\" (emoji with skin tone, combining accents), use the `unicode-segmentation` crate.",
    },
    LibEn {
        id: "std_slice_array",
        summary: "Fixed-size arrays, growable Vec and the &[T] slices both lend, with sorting, searching and windows.",
        description: "`[T; N]` has a fixed size on the stack; `Vec<T>` grows on the heap; `&[T]` is a borrowed view of part of either one.\nSlices have dozens of ready-made methods: `sort`, `binary_search`, `chunks`, `windows`, `split_at`, `contains`, `iter().rev()`, `rotate_left`, `dedup`.\nWrite functions that take `&[T]` instead of `&Vec<T>`: that way they accept arrays, vectors and parts of them.",
    },
    LibEn {
        id: "std_num",
        summary: "Numeric types, limits, safe conversions and the three ways to deal with overflow.",
        description: "Rust has integers of explicit size (`i8`..`i128`, `u8`..`u128`, `isize`/`usize`) and `f32`/`f64`.\nIn debug mode, overflow panics; in release, it wraps around. For control use `checked_*` (returns `Option`), `wrapping_*` (wraps around) or `saturating_*` (stops at the limit).\nConversions with `as` can truncate values; prefer `TryFrom`/`try_into()` when the value might not fit.",
    },
    LibEn {
        id: "std_any",
        summary: "Find out a value's type at runtime and store values of different types together.",
        description: "`dyn Any` holds any `'static` type and lets you try to convert it back with `downcast_ref::<T>()`.\n`TypeId::of::<T>()` identifies types uniquely; `type_name::<T>()` returns the name (good for debugging).\nIt is useful in plugin systems, game-engine resource maps and generic messages, but in most cases an `enum` is a better fit.",
    },
    LibEn {
        id: "std_macros",
        summary: "Write your own macros that generate code, like vec! and println!, with patterns and repetitions.",
        description: "`macro_rules!` matches the input against patterns and expands to Rust code before compilation.\nFragments such as `$x:expr`, `$t:ty`, `$name:ident` and repetitions `$( ... ),*` let you accept lists of any length.\nUse macros to remove repetitive code that functions cannot (variable number of arguments, generating structs, batches of tests).",
    },
    LibEn {
        id: "std_hash",
        summary: "The Hash trait that lets your types be HashMap/HashSet keys, and how to compute a fast hash.",
        description: "To be a `HashMap` key a type needs `Eq + Hash`; `#[derive(PartialEq, Eq, Hash)]` is almost always enough.\nIf two values are equal (`==`), their hashes must be equal: when implementing `Hash` by hand, use the same fields as `PartialEq`.\n`DefaultHasher` (SipHash) resists attacks; it is not cryptographic (for that use SHA-256 from the `sha2` crate).",
    },
    LibEn {
        id: "crate_serde_json",
        summary: "JSON in Rust: read and write with typed structs (serde) or with the dynamic Value type and the json! macro.",
        description: "With `#[derive(Serialize, Deserialize)]` any struct becomes JSON and back with `to_string`/`from_str`.\nWhen the format is unknown or changes a lot, use `serde_json::Value` and access fields with `v[\"field\"]`.\nAttributes such as `#[serde(rename_all = \"camelCase\")]`, `default` and `skip_serializing_if` adapt the format with no extra code.",
    },
    LibEn {
        id: "crate_chrono",
        summary: "Dates and times with time zones: now, formatting in any local style, adding days and computing differences.",
        description: "`Local::now()` and `Utc::now()` give the current moment; `NaiveDate`/`NaiveDateTime` represent dates without a time zone (like a date of birth).\n`format(\"%d/%m/%Y %H:%M\")` formats and `NaiveDate::parse_from_str` reads text. `Duration` (or `TimeDelta`) adds and subtracts intervals.\nA newer alternative: the `jiff` crate; to just measure execution time, use `std::time::Instant`.",
    },
    LibEn {
        id: "crate_base64",
        summary: "Encode bytes as Base64 text (e-mail, JSON, data URLs, tokens) and decode them back.",
        description: "Base64 turns any byte sequence into ASCII text that is safe to transmit. It is not encryption: anyone can decode it.\nVersion 0.22 uses \"engines\": `STANDARD` (with `+/` and `=`), `URL_SAFE_NO_PAD` (for URLs and JWT) and others.\nImport the `Engine` trait to get `.encode()` and `.decode()`.",
    },
    LibEn {
        id: "crate_url",
        summary: "Read, validate and build web addresses: scheme, domain, path, query parameters and fragment.",
        description: "`Url::parse` follows the WHATWG standard (the same as browsers) and rejects malformed addresses.\nYou access each part (`host_str`, `path`, `query_pairs`) and build new URLs with `join` and `query_pairs_mut`, with character encoding done automatically.\nThe RRS uses this idea to open only checked `https://` links.",
    },
    LibEn {
        id: "crate_bytes",
        summary: "Byte buffers that are cheap to clone and slice (the base of tokio, hyper and reqwest) for network protocols.",
        description: "`Bytes` is a reference-counted piece of memory: cloning and slicing do not copy the data.\n`BytesMut` is the write buffer; `freeze()` turns it into `Bytes`. The `Buf` and `BufMut` traits read and write big/little-endian integers.\nIdeal for building and interpreting binary protocol packets.",
    },
    LibEn {
        id: "crate_flate2",
        summary: "Compress and decompress with gzip, zlib and deflate, in memory or straight from files.",
        description: "`flate2` offers encoders and decoders that work as `Write`/`Read`: you write plain data and get compressed output (or the reverse).\n`GzEncoder` produces `.gz` files compatible with any tool; `Compression::best()` compresses more, `fast()` goes faster.\nThe default backend is 100% Rust (miniz_oxide).",
    },
    LibEn {
        id: "crate_zip",
        summary: "Create and extract .zip files, listing the contents and avoiding dangerous paths (\"zip slip\").",
        description: "`ZipWriter` creates zip files entry by entry; `ZipArchive` reads, lists and extracts.\nWhen extracting, use `enclosed_name()`: it rejects paths with `..` or absolute paths that would write outside the destination folder (the RRS does exactly this for downloads).\nSupports deflate, and optionally bzip2, zstd and AES.",
    },
    LibEn {
        id: "crate_egui",
        summary: "\"Immediate mode\" graphical interface in pure Rust: the RRS itself is built with egui.",
        description: "Instead of creating and updating widgets, you describe the whole screen every frame: `if ui.button(\"Save\").clicked() { .. }`.\n`eframe` opens the window and runs on Windows, Linux, macOS and the web (WebAssembly).\nIt has buttons, text fields, sliders, tables, plots (egui_plot), images (egui_extras) and light/dark themes.",
    },
    LibEn {
        id: "crate_iced",
        summary: "Elm-style graphical interface: state, messages and a view function that describes the screen.",
        description: "In `iced` the screen is a function of the state (`view`) and every interaction produces a message handled in `update`. This keeps the data flow predictable.\nIt has ready-made widgets, themes and animations and runs on Windows, Linux, macOS and the web. It is used by the COSMIC desktop environment.\nAlternatives: `egui` (immediate mode), `slint` (its own UI language) and `tauri` (HTML/CSS with a Rust backend).",
    },
    LibEn {
        id: "crate_tauri",
        summary: "Desktop and mobile apps with an HTML/CSS/JS interface and Rust logic, producing small installers.",
        description: "Tauri uses the system's built-in browser engine (WebView2 on Windows) instead of shipping a whole Chromium like Electron: apps are only a few MB.\nRust functions marked with `#[tauri::command]` are called from JavaScript with `invoke(\"name\", { args })`.\nCreate projects with `cargo create-tauri-app`; the bundler produces .msi/.exe, .dmg, .deb and APK.",
    },
    LibEn {
        id: "crate_actix_web",
        summary: "Mature, very fast web framework: routes, JSON, shared state and middleware.",
        description: "Routes are async functions marked with `#[get(\"/path\")]`, `#[post(..)]`; extractors (`web::Path`, `web::Json`, `web::Data`) read the request already typed.\nIt is among the fastest web frameworks in benchmarks and runs on tokio.\nAlternatives: `axum` (from the tokio team) and `rocket` (focused on ergonomics).",
    },
    LibEn {
        id: "crate_redb",
        summary: "Embedded pure-Rust key-value database with ACID transactions and typed tables, in a single file.",
        description: "`redb` stores data in one file, like SQLite, but with a typed key-value API (no SQL) and no C code.\nWrite transactions are atomic and read transactions do not block; ideal for settings, caches and indexes in desktop apps.\nAlternatives: `sled` (key-value), `rusqlite` (SQL) and `fjall` (LSM-tree).",
    },
    LibEn {
        id: "crate_strum",
        summary: "Superpowers for enums: convert to and from text, list every variant and count how many there are.",
        description: "With `strum` derives an enum gets automatic `Display` and `FromStr` (`\"Red\".parse()`), iteration over all variants (`EnumIter`) and the count (`EnumCount`).\n`#[strum(serialize = \"...\")]` changes each variant's text; `AsRefStr` and `IntoStaticStr` return `&'static str` without allocating.\nVery useful for menus, settings and command-line options.",
    },
    LibEn {
        id: "crate_glam",
        summary: "Fast math for games and graphics: vectors, matrices and quaternions with SIMD (used by Bevy).",
        description: "Types such as `Vec2`, `Vec3`, `Mat4` and `Quat` with overloaded operators and ready-made game functions: dot product, normalize, interpolate, rotate.\nIt uses CPU SIMD instructions when available. It is the math foundation of the Bevy engine.\nFor general linear algebra (matrices of any size), see `nalgebra`.",
    },
    LibEn {
        id: "crate_nalgebra",
        summary: "Complete linear algebra: matrices of any size, linear systems, inverse, determinant and decompositions.",
        description: "`nalgebra` covers everything from 3D vectors to large dynamic matrices, with sizes checked at compile time when known (`Matrix3`) or at runtime (`DMatrix`).\nIt solves linear systems and computes inverses, determinants, eigenvalues and LU, QR and SVD decompositions.\nUsed in robotics, physics (rapier), computer vision and engineering.",
    },
    LibEn {
        id: "crate_macroquad",
        summary: "Simple 2D games that are quick to start, with no setup: draw, read the keyboard and you're done.",
        description: "`macroquad` is inspired by raylib: an async `main` function with a loop that draws every frame.\nIt works on Windows, Linux, macOS, the web and mobile, with no system dependencies. Great for learning and for game jams.\nFor larger games, with ECS and a scene editor, see `bevy`.",
    },
    LibEn {
        id: "crate_argon2",
        summary: "Store passwords the right way: Argon2id hashing with a random salt (winner of the Password Hashing Competition).",
        description: "Passwords must never be stored as plain text or with plain SHA-256. Argon2id is slow on purpose and uses a lot of memory, which makes GPU attacks hard.\nThe result (PHC format) already includes the algorithm, the parameters and the salt: store that whole string in the database.\nTo check a login, use `verify_password`, which compares in constant time.",
    },
    LibEn {
        id: "crate_aes_gcm",
        summary: "Authenticated symmetric encryption (AES-256-GCM) in pure Rust, audited, from the RustCrypto project.",
        description: "AES-GCM encrypts and at the same time protects against tampering: if someone changes a byte, decryption fails.\nEach message needs a unique nonce (12 bytes) for the same key; store it alongside the ciphertext (it is not secret).\nThe 32-byte key must come from a secure generator or from a password passed through Argon2/PBKDF2.",
    },
    LibEn {
        id: "crate_rustyline",
        summary: "Interactive command line (REPL) with history, arrow keys, Ctrl+R and editing like a Linux terminal.",
        description: "`rustyline` reads user lines with full editing: arrow keys, Home/End, history saved to a file, search with Ctrl+R, and Ctrl+C/Ctrl+D handled.\nIt is the base of REPLs such as those of scripting languages and database clients.\nYou can add autocompletion and syntax highlighting by implementing the crate's traits.",
    },
    LibEn {
        id: "crate_unicode_segmentation",
        summary: "Count and cut text the way the user sees it (graphemes): composed emojis, combining accents and words.",
        description: "One \"visible character\" can be several `char`s: 👨‍👩‍👧 is 5 chars, and \"é\" can be \"e\" + a combining accent.\n`graphemes(true)` splits text into graphemes, the way an editor's cursor moves; `unicode_words()` separates words following the Unicode standard.\nUse it to limit name lengths, cut text without breaking emojis and reverse strings correctly.",
    },
    LibEn {
        id: "crate_smallvec",
        summary: "A vector that keeps the first N items on the stack and only moves to the heap beyond that.",
        description: "Many real-world lists are almost always small (arguments, children of a node, tags). `SmallVec<[T; N]>` avoids allocating memory in those cases.\nIt has practically the same API as `Vec` and \"spills\" onto the heap transparently when it grows.\nMeasure before switching: for large lists a plain `Vec` is just as good or better.",
    },
    LibEn {
        id: "crate_scraper",
        summary: "Read HTML pages and extract data with CSS selectors (as in the browser), using the same parser as Firefox.",
        description: "`scraper` interprets HTML (even malformed) with `html5ever` from the Servo project and lets you find elements with CSS selectors: `\"div.price > span\"`, `\"a[href]\"`.\nCombine it with `reqwest` to download the page. Respect `robots.txt` and the sites' terms of use.",
    },
    LibEn {
        id: "crate_plotters",
        summary: "Pure-Rust charts (lines, bars, scatter, histograms) saved as PNG or SVG.",
        description: "`plotters` draws charts on several \"backends\": a PNG image, SVG, an app window or a canvas on the web.\nYou set up the axes with `ChartBuilder`, draw series with `LineSeries`, `PointSeries` or `Histogram` and you're done.\nGood for automatic reports, dashboards and data analysis alongside `polars`.",
    },
];

/// (número, título, resumo) dos capítulos do Livro, em inglês.
pub static CAPITULOS: &[(usize, &str, &str)] = &[
    (1, "Getting Started", "Installing rustup, a first Hello World with rustc and an introduction to the Cargo package manager."),
    (2, "Programming a Guessing Game", "First hands-on project: let, mut, match, io::stdin(), error handling and the rand crate."),
    (3, "Common Programming Concepts", "Variables, immutability by default, primitive types, functions and control flow."),
    (4, "Understanding Ownership", "Rust's central concept: ownership, stack and heap rules, references, borrowing and slices."),
    (5, "Using Structs to Structure Related Data", "Defining and instantiating structs, classic structs, tuple structs and impl method blocks."),
    (6, "Enums and Pattern Matching", "Enums carrying data, the match operator, Option<T> instead of null and if let syntax."),
    (7, "Managing Growing Projects with Packages, Crates, and Modules", "The module system, absolute and relative paths, pub, use and splitting code into files."),
    (8, "Common Collections (Vector, String, HashMap)", "Dynamic heap structures: Vec<T>, UTF-8 strings and HashMap<K, V>."),
    (9, "Error Handling", "Unrecoverable errors with panic! and recoverable errors with Result<T, E> and the ? operator."),
    (10, "Generic Types, Traits, and Lifetimes", "Abstraction with generic types, polymorphism through traits and validity guarantees with lifetimes ('a)."),
    (11, "Writing Automated Tests", "Anatomy of unit tests with #[test], assert!, assert_eq!, should_panic, and integration tests."),
    (12, "An I/O Project: Building Minigrep", "A complete project building a grep-like CLI tool: arguments, reading files and TDD."),
    (13, "Functional Language Features: Iterators and Closures", "Closures capturing their environment, the Iterator trait, iterator adapters and zero-cost abstraction."),
    (14, "More About Cargo and Crates.io", "Release/dev build profiles, documentation with rustdoc, workspaces and publishing to crates.io."),
    (15, "Smart Pointers", "Box<T> for the heap, Rc<T> for reference counting, RefCell<T> for interior mutability, and drop."),
    (16, "Fearless Concurrency", "Threads with std::thread, message passing through mpsc channels and shared state with Arc<Mutex<T>>."),
    (17, "Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams", "Futures, async/await, running concurrent tasks, streams and how async compares with threads."),
    (18, "Object-Oriented Programming Features", "Encapsulation, dynamic polymorphism with trait objects (dyn Trait) and implementing the State pattern."),
    (19, "Patterns and Matching", "Where patterns can be used (match, if let, while let, for), refutable patterns and guards."),
    (20, "Advanced Features", "Unsafe Rust, advanced traits, advanced types, raw pointers and declarative/procedural macros."),
    (21, "Final Project: Building a Multithreaded Web Server", "Final project: a TCP listener, parsing HTTP requests and building a ThreadPool with channels."),
];

/// Rótulos curtos (nível, categoria da lição, categoria da biblioteca): (português, inglês).
pub static ROTULOS: &[(&str, &str)] = &[
    ("Básico", "Basic"),
    ("Intermediário", "Intermediate"),
    ("Avançado", "Advanced"),
    ("Abstração", "Abstraction"),
    ("Coleções", "Collections"),
    ("Concorrência", "Concurrency"),
    ("Funcional", "Functional"),
    ("I/O", "I/O"),
    ("Lógica", "Logic"),
    ("Memória", "Memory"),
    ("Modelagem", "Modeling"),
    ("Ponteiros", "Pointers"),
    ("Projeto", "Project"),
    ("Segurança", "Security"),
    ("Coleções (std::collections)", "Collections (std::collections)"),
    ("Concorrência & Sincronização (std::sync, atomics)", "Concurrency & Synchronization (std::sync, atomics)"),
    ("Arquivos & Entrada/Saída (std::fs, std::io)", "Files & Input/Output (std::fs, std::io)"),
    ("Redes & Web (std::net, axum, reqwest)", "Networking & Web (std::net, axum, reqwest)"),
    ("Processos & Sistema (std::process, std::env, sysinfo)", "Processes & System (std::process, std::env, sysinfo)"),
    ("Tipos & Memória (std::cell, std::mem, Box)", "Types & Memory (std::cell, std::mem, Box)"),
    ("Top Crates do Ecossistema (serde, tokio, clap, etc.)", "Top Ecosystem Crates (serde, tokio, clap, etc.)"),
    ("Jogos & Gráficos (bevy, wgpu)", "Games & Graphics (bevy, wgpu)"),
    ("Bancos de Dados (sqlx, rusqlite)", "Databases (sqlx, rusqlite)"),
    ("Texto & Formatação (String, fmt, regex, Unicode)", "Text & Formatting (String, fmt, regex, Unicode)"),
    ("Traits, Genéricos & Erros (Option, Result, closures)", "Traits, Generics & Errors (Option, Result, closures)"),
    ("Segurança & Criptografia (hash, TLS, senhas)", "Security & Cryptography (hashing, TLS, passwords)"),
    ("Ciência de Dados & Matemática (polars, ndarray, nalgebra)", "Data Science & Math (polars, ndarray, nalgebra)"),
    ("Interfaces Gráficas & Terminal (egui, iced, ratatui)", "Graphical & Terminal Interfaces (egui, iced, ratatui)"),
];

pub fn licao(id: &str) -> Option<&'static LicaoEn> {
    LICOES.iter().find(|l| l.id == id)
}

pub fn lib(id: &str) -> Option<&'static LibEn> {
    LIBS.iter().find(|l| l.id == id)
}

pub fn capitulo(numero: usize) -> Option<(&'static str, &'static str)> {
    CAPITULOS.iter().find(|c| c.0 == numero).map(|c| (c.1, c.2))
}

/// Rótulo no idioma pedido; sem tradução cadastrada, devolve o português.
pub fn rotulo(lang: Lang, pt: &'static str) -> &'static str {
    if lang == Lang::En {
        if let Some((_, en)) = ROTULOS.iter().find(|(p, _)| *p == pt) {
            return en;
        }
    }
    pt
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learn::LESSONS;
    use crate::rust_lib::{LibCategory, RUST_BOOK_CHAPTERS, RUST_LIBS};

    #[test]
    fn toda_licao_tem_ingles_completo() {
        assert_eq!(LICOES.len(), LESSONS.len(), "tradução sobrando ou faltando");
        for l in LESSONS {
            let en = licao(l.id).unwrap_or_else(|| panic!("lição {} sem inglês", l.id));
            for (campo, texto) in [("title", en.title), ("summary", en.summary), ("explanation", en.explanation), ("challenge", en.challenge)] {
                assert!(!texto.trim().is_empty(), "lição {} sem {campo} em inglês", l.id);
            }
            assert_ne!(en.explanation, l.explanation, "lição {} com explicação igual ao português", l.id);
            assert_ne!(rotulo(Lang::En, l.level), l.level, "nível {} sem inglês", l.level);
            assert!(ROTULOS.iter().any(|(p, _)| *p == l.category), "categoria {} sem inglês", l.category);
        }
    }

    #[test]
    fn todo_item_da_biblioteca_tem_ingles() {
        assert_eq!(LIBS.len(), RUST_LIBS.len(), "tradução sobrando ou faltando");
        for item in RUST_LIBS {
            let en = lib(item.id).unwrap_or_else(|| panic!("item {} sem inglês", item.id));
            assert!(!en.summary.trim().is_empty() && !en.description.trim().is_empty(), "item {} incompleto", item.id);
            assert_ne!(en.summary, item.summary, "item {} com resumo igual ao português", item.id);
        }
        for cat in LibCategory::all() {
            assert_ne!(rotulo(Lang::En, cat.label()), cat.label(), "categoria {:?} sem inglês", cat);
        }
    }

    #[test]
    fn todo_capitulo_tem_ingles() {
        assert_eq!(CAPITULOS.len(), RUST_BOOK_CHAPTERS.len());
        for ch in RUST_BOOK_CHAPTERS {
            let (t, s) = capitulo(ch.number).unwrap_or_else(|| panic!("capítulo {} sem inglês", ch.number));
            assert!(!t.is_empty() && !s.is_empty());
        }
    }

    #[test]
    fn portugues_continua_igual() {
        assert_eq!(rotulo(Lang::Pt, "Básico"), "Básico");
        assert_eq!(rotulo(Lang::En, "Básico"), "Basic");
        assert_eq!(rotulo(Lang::En, "texto sem tradução"), "texto sem tradução");
    }
}
