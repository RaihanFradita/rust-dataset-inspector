fn main() {
    let project_name = "rust-dataset-inspector";
    let developer = "Raihan Fradita";
    let version = "0.1.0";
    let language = "Rust";
    let description = "proyek dasar dataset inspector menggunakan bahasa pemrograman Rust";
    let dataset_name = "student.csv";
    let total_records = 15;
    let total_columns = 20;
    let missing_values = 8;
    let valid_record = total_records - missing_values;
    let mut total_records = 12;

    if missing_values == 0 {
        println!("Status: Dataset clean");
    } else if missing_values < 10 {
        println!("Status: Dataset Warning");
    } else {
        println!("Status: Dataset Critical");
    }

    println!("==========================");
    println!(" DATASET INSPECTOR");
    println!("==========================");

    println!("Project Name: {}", project_name);
    println!("Developer: {}", developer);
    println!("Version: {}", version);
    println!("Language: {}", language);
    println!("Description: {}", description);
    println!("Dataset Name: {}", dataset_name);
    println!("Total Records: {}", total_records);
    println!("Total Columns: {}", total_columns);
    println!("Missing Values: {}", missing_values);
    println!("Valid Records: {}", valid_record);
    println!("==========================");
    println!("application is running...");
}