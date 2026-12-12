
fn main() {
    // Project Information
    let project_name = "rust-dataset-inspector";
    let developer = "Raihan Fradita";
    let version = "0.1.0";
    let language = "Rust";
    let description =
        "Proyek dasar dataset inspector menggunakan bahasa pemrograman Rust";

    // Dataset Information
    let dataset_name = "student.csv";
    let total_records = 10;
    let total_columns = 5;

    // Dataset Quality Information
    let missing_values = 0;
    let missing_records = 0;
    let valid_records = total_records - missing_records;

    // Dataset Status
    if missing_values == 0 {
        println!("Status: Dataset Clean");
    } else if missing_values < 10 {
        println!("Status: Dataset Warning");
    } else {
        println!("Status: Dataset Critical");
    }

    // Display Project Information
    println!("==========================");
    println!("     DATASET INSPECTOR");
    println!("==========================");

    println!("Project Name: {}", project_name);
    println!("Developer: {}", developer);
    println!("Version: {}", version);
    println!("Language: {}", language);
    println!("Description: {}", description);

    println!("--------------------------");

    // Display Dataset Information
    println!("Dataset Name: {}", dataset_name);
    println!("Total Records: {}", total_records);
    println!("Total Columns: {}", total_columns);
    println!("Missing Values: {}", missing_values);
    println!("Missing Records: {}", missing_records);
    println!("Valid Records: {}", valid_records);

    println!("--------------------------");

    // Record Classification
    println!("Record Classification:");

    for record in 1..=total_records {
        if record <= 5 {
            println!("Record {}: Group A", record);
        } else if record <= 10 {
            println!("Record {}: Group B", record);
        } else {
            println!("Record {}: Group C", record);
        }
    }

    println!("==========================");

    // Dataset Cleaning Status
    if missing_values == 0 {
        println!("Dataset is clean!");
    } else {
        println!("Dataset needs cleaning!");
    }

    println!("Application is running...");
}
