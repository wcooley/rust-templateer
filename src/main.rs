use clap::Parser;
use ini::Ini;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::collections::{HashMap, HashSet};

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct CliArgs {
    #[arg(long, short, help="Template file")]
    template: PathBuf,

    #[arg(long, short, help="Variable input file")]
    input: Option<PathBuf>,

    #[arg(long, short, help="Output file or stdout")]
    output: Option<PathBuf>,

    #[arg(long, short, help="Edit variables interactivesly")]
    edit: bool,

    #[arg(long, short, help="List available template variables")]
    list: bool,

}

fn main() {
    let args = CliArgs::parse();
    // println!("Args: {:?}", args);

    let template = fs::read_to_string(args.template.as_path()).expect("Failed to read input");
    let vars = template_string_to_vars(&template);

    // println!("Template text:\n{}", template);
    if args.list {
        print_vars_list(&vars);
        return;
    }

    let vars_map = fill_variables(vars, &args.input);

    // _print_vars_map(&vars_map);

    let rendered_text = expand_template(&template, &vars_map);

    println!("{}", rendered_text);
}

fn print_vars_list(vars: &Vec<String>) {
    println!("Variables:");
    for var in vars.iter() {
       println!("{}", var);
    }
}

fn _print_vars_map(vars: &HashMap<String, String>) {
    for (key, val) in vars.iter() {
        println!("{} = {}", key, val);
    }
}

fn template_string_to_vars(template: &str) -> Vec<String> {
    let mut vars = Vec::new();
    let re = regex::regex!(r"@@(\w+)@@");

    for (_, [var]) in re.captures_iter(template).map(|c| c.extract()) {
        vars.push(var.to_string());
    }
    vars
}

fn fill_variables(vars: Vec<String>, input: &Option<PathBuf>) -> HashMap<String, String> {

    let mut vars_map: HashMap<String, String>;

    if let Some(input) = input {
        // Populate vars_map from input file
        vars_map = fill_variables_from_file(&vars, input);
    }
    else {
        vars_map = HashMap::new();
    }
    // Populate vars_map from env
    let env_map = fill_variables_from_env(&vars, env_var);

    vars_map.extend(env_map);

    vars_map
}

fn fill_variables_from_env(vars: &Vec<String>,
                           env_var: fn(&String) -> Option<String>
) -> HashMap<String, String> {
    let mut vars_map: HashMap<String, String> = HashMap::with_capacity(vars.len());

    for var in vars.iter() {
        if let Some(val) = env_var(var) {
            vars_map.insert(var.to_string(), val);
        }
    }
    vars_map
}

fn fill_variables_from_file(vars: &Vec<String>, input_path: &PathBuf) -> HashMap<String, String> {
    let vars_set: HashSet<String> = vars.iter().cloned().collect();

    let mut vars_map: HashMap<String, String> = HashMap::new();

    let input_str= fs::read_to_string(input_path.as_path()).expect("Failed to read input");

    let mut ini_vars = Ini::load_from_str(&input_str).expect("Failed to parse config");

    if let Some(props) = ini_vars.delete(None::<String>) {
        vars_map = props.into_iter().filter(|(k,_v)| vars_set.contains(k)).collect();
    }

    vars_map
}

fn env_var(var: &String) -> Option<String> {
    match env::var_os(var) {
        Some(os_str) => os_str.into_string().ok(),
        None => None,
    }
}

fn expand_template(template: &str, vars_map: &HashMap<String, String>) -> String {
    let mut result = template.to_string();

    for (key, val) in vars_map.iter() {
        let tpl_var = format!("@@{key}@@");
        result = result.replace(&tpl_var, &val);
    }

    result
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_template_string_to_vars() {

        let result = template_string_to_vars(String::from("@@ONE@@\n@@TWO@@\n@@THREE@@").as_str());
        assert_eq!(result, vec!["ONE", "TWO", "THREE"]);

        let result = template_string_to_vars("@@ONE@@ @@TWO@@");
        assert_eq!(result, vec!["ONE", "TWO"]);

        let empty_vec: Vec<String> = Vec::new();
        assert_eq!(template_string_to_vars(""), empty_vec);
    }

    #[test]
    fn test_env_var() {
        assert!(env_var(&String::from("HOME")).unwrap().len() > 0);
        assert_eq!(env_var(&String::from("NO_SUCH_VARIABLE_SHOULD_EXIST__REALLY__DONT__DO_IT")).or(None), None);
    }

    #[test]
    fn test_expand_template() {
        let vars_map: HashMap<String, String> = HashMap::from([
            ("ONE".to_string(), "EINS".to_string()),
            ("TWO".to_string(), "ZWEI".to_string()),
        ]);

        let template = String::from("SAMPLE @@ONE@@ @@THREE@@ ELPMAS");
        let expected_result = String::from("SAMPLE EINS @@THREE@@ ELPMAS");

        assert_eq!(expand_template(&template, &vars_map), expected_result);
    }
}
