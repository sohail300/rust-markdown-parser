use clap::Parser;
use maud::{DOCTYPE, Markup, PreEscaped, html};
use pulldown_cmark::{Options, Parser as MarkdownParser};
use std::fs;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    input: String,
}

fn render_html_page(html_output: &str) -> Markup {
    html! {
            (DOCTYPE)

            html {

            head {
            title {
                "MD to HTML Conversion"
            }
        }

            body {
            (PreEscaped(html_output.to_string()))
            }
        }
    }
}

fn main() {
    let args = Args::parse();

    let input = fs::read_to_string(args.input);

    let markdown_input;

    match input {
        Ok(input) => markdown_input = input,
        Err(err) => panic!("Error in input file: {}.", err),
    }

    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = MarkdownParser::new_ext(&markdown_input, options);

    let mut html_output = String::new();
    pulldown_cmark::html::push_html(&mut html_output, parser);

    let rendered_html = render_html_page(&html_output).into_string();

    let output = fs::write("./src/sample.html", rendered_html);

    match output {
        Ok(_) => println!("Output file created."),
        Err(err) => println!("Error occured while creating output file: {}", err),
    }
}
