//! Localize the human-readable help. Completions and MCP keep using the original command tree.
use clap::builder::StyledStr;
use clap::error::ErrorKind;
use clap::{ArgMatches, Command};
use std::io::{self, Write};
use sunrise_launcher::i18n::{self, tr, tr_key, Language};

fn translated(text: Option<&StyledStr>) -> Option<String> {
    let original = text?.to_string();
    let translation = tr(&original);
    (translation != original).then(|| translation.to_owned())
}

fn localize(mut cmd: Command) -> Command {
    if let Some(text) = translated(cmd.get_about()) {
        cmd = cmd.about(text);
    }
    if let Some(text) = translated(cmd.get_long_about()) {
        cmd = cmd.long_about(text);
    }
    if let Some(text) = translated(cmd.get_after_help()) {
        cmd = cmd.after_help(text);
    }
    cmd.mut_args(|mut arg| {
        if let Some(text) = translated(arg.get_help()) {
            arg = arg.help(text);
        }
        if let Some(text) = translated(arg.get_long_help()) {
            arg = arg.long_help(text);
        }
        arg
    })
    .mut_subcommands(localize)
}

pub(super) fn matches(cmd: Command) -> ArgMatches {
    if i18n::current() == Language::English || std::env::args_os().len() == 1 {
        return cmd.get_matches();
    }
    localize(cmd).try_get_matches().unwrap_or_else(|error| {
        if !matches!(
            error.kind(),
            ErrorKind::DisplayHelp | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        ) {
            error.exit();
        }
        // Clap supplies these pieces while rendering, outside its command and argument metadata.
        let rendered = error.to_string();
        let mut help = rendered.clone();
        for key in [
            tr_key("Usage:"),
            tr_key("Commands:"),
            tr_key("Arguments:"),
            tr_key("Options:"),
            tr_key("[OPTIONS]"),
            tr_key("[COMMAND]"),
            tr_key("<COMMAND>"),
            tr_key("[possible values: "),
            tr_key("[default: "),
            tr_key("[aliases: "),
            tr_key("Possible values:"),
            tr_key("Print this message or the help of the given subcommand(s)"),
            tr_key("Print help for the subcommand(s)"),
            tr_key("Print help (see more with '--help')"),
            tr_key("Print help (see a summary with '-h')"),
            tr_key("Print help"),
            tr_key("Print version"),
        ] {
            let value = tr(key);
            if value != key {
                help = help.replace(key, value);
            }
        }
        if help == rendered {
            error.exit();
        }
        if error.use_stderr() {
            let _ = io::stderr().lock().write_all(help.as_bytes());
        } else {
            let _ = io::stdout().lock().write_all(help.as_bytes());
        }
        std::process::exit(error.exit_code())
    })
}
