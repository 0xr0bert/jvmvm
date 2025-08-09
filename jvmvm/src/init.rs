use clap::ValueEnum;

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
'    else' \
'        "{exe}" $argv' \
'    end' \
'end' | source
            "#
            );
        }
    }

    Ok(())
}

#[derive(Copy, Clone, ValueEnum)]
pub enum Shell {
    Fish,
}
