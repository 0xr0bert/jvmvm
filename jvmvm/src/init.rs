use clap::ValueEnum;
use std::env;

#[derive(Copy, Clone, ValueEnum)]
#[allow(clippy::enum_variant_names)]
pub enum Shell {
    Fish,
    Bash,
    Zsh,
    PowerShell,
}

pub fn output_init(shell: &Shell) -> Result<(), Box<dyn std::error::Error>> {
    let exe = env::current_exe()?.display().to_string();

    match shell {
        Shell::Fish => {
            println!(
                r#"
            printf "%s\n" \
'function jvmvm' \
'    if test "$argv[1]" = "use"' \
'        "{exe}" $argv | source' \
'    else if test "$argv[1]" = "use-default"' \
'        "{exe}" $argv | source' \
'    else' \
'        "{exe}" $argv' \
'    end' \
'end' | source
            jvmvm use-default
            "#
            );
        }
        Shell::Bash | Shell::Zsh => {
            println!(
                r#"jvmvm() {{    case "$1" in        use|use-default)            eval "$("{exe}" "$@")"            ;;        *)            "{exe}" "$@"            ;;    esac }}; jvmvm use-default"#
            );
        }
        Shell::PowerShell => {
            println!(
                r#"
function jvmvm {{
    param(
        [Parameter(ValueFromRemainingArguments = $true)]
        [string[]] $Args
    )
    if ($Args.Length -gt 0 -and ($Args[0] -eq 'use' -or $Args[0] -eq 'use-default')) {{
        & "{exe}" @Args | Out-String | Invoke-Expression
    }} else {{
        & "{exe}" @Args
    }}
}}
jvmvm use-default
"#
            );
        }
    }

    Ok(())
}
