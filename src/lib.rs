use sieve::{Compiler, Event, Input, Runtime, Sieve};

/// Resulting actions produced by executing a Sieve script against a message.
#[derive(Default, Debug)]
pub struct ActionResult {
    pub fileinto: Vec<String>,
    pub flags: Vec<String>,
}

impl ActionResult {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            fileinto: Vec::with_capacity(capacity),
            flags: Vec::with_capacity(capacity),
        }
    }
}

/// Compile the provided Sieve script and execute it against the given message.
/// Execute the provided Sieve script against the given message.
/// Returns the actions requested by the script.
pub fn actions_for_script(compiled: Sieve, message: &str, includes: &std::path::Path) -> ActionResult {
    let runtime = Runtime::new();
    let mut instance = runtime.filter(message.as_bytes());
    let mut input = Input::script("test", compiled);
    let mut result = ActionResult::with_capacity(8);
    let compiler = Compiler::new();

    while let Some(run) = instance.run(input) {
        match run {
            Ok(event) => match event {
                Event::MailboxExists { .. }
                | Event::ListContains { .. }
                | Event::DuplicateId { .. } => {
                    // Our tests don't have existing mailboxes or lists.
                    input = false.into();
                }
                Event::FileInto { folder, flags, .. } => {
                    result.fileinto.push(folder);
                    result.flags.extend(flags);
                    input = true.into();
                }
                Event::Keep { flags, .. } => {
                    result.flags.extend(flags);
                    input = true.into();
                }
                Event::Discard
                | Event::Reject { .. }
                | Event::SendMessage { .. }
                | Event::Notify { .. }
                | Event::CreatedMessage { .. }
                | Event::SetEnvelope { .. }
                | Event::Function { .. } => {
                    input = true.into();
                }
                Event::IncludeScript { name, optional } => {
                    let path = includes.join(name.as_str());
                    if let Ok(path) = path.canonicalize() {
                        assert!(path.starts_with(includes), "include escapes script directory");
                        let bytes = std::fs::read(path).expect("read include");
                        let script = compiler.compile(&bytes).expect("compile include");
                        input = Input::script(name, script);
                    } else if optional {
                        input = Input::False;
                    } else {
                        panic!("include script not found: {}", name);
                    }
                }
            },
            Err(e) => panic!("Sieve execution failed: {:?}", e),
        }
    }

    result
}

/// Compile the provided Sieve script and execute it against the given message.
/// Returns the actions requested by the script.
///
/// For simplicity the runtime assumes that queried mailboxes do not exist and
/// ignores other external tests.
pub fn actions_for_message(script: &[u8], message: &str) -> ActionResult {
    let compiler = Compiler::new();
    let compiled = compiler.compile(script).expect("compile sieve");
    actions_for_script(compiled, message, &std::env::current_dir().expect("working directory"))
}

/// Compatibility wrapper returning only folders that the script files into.
pub fn folders_for_message(script: &[u8], message: &str) -> Vec<String> {
    actions_for_message(script, message).fileinto
}

