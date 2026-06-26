use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use rkyv::rancor::Error;
use rkyv::{Archive, Serialize, Deserialize};
// use serde::Serialize;

#[derive(Default, Archive, Serialize, Deserialize)]
pub struct GeoName {
    pub city_name: String,
    pub lat: f32,
    pub lon: f32,
    country_code: String,
    admin1_code: String,
    pub tz: String
}

pub type CityTree = BTreeMap<String, Vec<GeoName>>;
pub type CountryMap = HashMap<String, CityTree>;


fn main() {
    let filename = "cities15000.txt";

    let file = match File::open(filename) {
        Ok(file) => file,
        Err(err) => panic!("Could not open file: {}", err),
    };

    let reader = BufReader::new(file);

    let mut tz_map = CountryMap::new();

    for line in reader.lines() {
        match line {
            Ok(line) => {
                let mut geo_name = GeoName::default();

                let row = line.split("\t");
                
                for (i, col) in row.enumerate(){
                    match i {
                        1 => geo_name.city_name = col.to_string(),
                        4 => geo_name.lat = col.parse::<f32>().unwrap(),
                        5 => geo_name.lon = col.parse::<f32>().unwrap(),
                        8 => geo_name.country_code = col.to_string(),
                        10 => geo_name.admin1_code = col.to_string(),
                        17 => geo_name.tz = col.to_string(),
                        _ => {}
                    }
                }

                let cc = geo_name.country_code.clone();
                let city_key = geo_name.city_name.to_lowercase();

                tz_map
                .entry(cc)
                .or_default()
                .entry(city_key)
                .or_default()
                .push(geo_name);
            },
            Err(err) => panic!("Could not read line: {}", err),
        }
    };    

    println!("Data parsed! Writing to JSON file...");

    // // 1. Create the output file
    // let out_file = File::create("preview_cities.json")
    //     .expect("Could not create output file");

    // // 2. Stream the tz_map directly into the file as formatted JSON
    // serde_json::to_writer_pretty(out_file, &tz_map)
    //     .expect("Could not serialize to JSON");

    // println!("Done! Check your folder for 'preview_cities.json'");

////////////////////////////////////////////////////////////////////////////////////////////////////

   // 1. Serialize the map into raw bytes using rkyv
    // The 1024 is the amount of scratch space allocated for serialization
    let bytes = rkyv::to_bytes::<Error>(&tz_map)
        .expect("Failed to serialize with rkyv");

    // 2. Create the binary output file
    let mut out_file = File::create("cities.bin")
        .expect("Could not create output file");

    // 3. Write the raw bytes to the hard drive
    out_file.write_all(&bytes)
        .expect("Could not write to file");

    println!("Done! Check your folder for 'cities.bin'");

}