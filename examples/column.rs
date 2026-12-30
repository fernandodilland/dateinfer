//! What to do with a column that has some values that are not dates, and one that is not clear.

use dateinfer::Column;

fn show(name: &str, values: &[&str]) {
    let mut column = Column::new();
    let wrong: Vec<&&str> = values.iter().filter(|value| !column.add(value)).collect();

    println!("{name}");
    match column.only() {
        Some(format) => println!("  The format is {format}"),
        None => println!("  It is not clear. Which one is it?"),
    }
    for format in column.formats() {
        println!(
            "  {format:10} from {:?} to {:?}",
            format.earliest(),
            format.latest()
        );
    }
    if !wrong.is_empty() {
        println!("  Without {wrong:?}");
    }
}

fn main() {
    show(
        "Invoices",
        &[
            "03/04/2026",
            "",
            "11/04/2026",
            "N/A",
            "25/04/2026",
            "31/04/2026",
        ],
    );
    show("Visits", &["04/05/26", "04/06/26", "04/07/26", "04/09/26"]);
}
