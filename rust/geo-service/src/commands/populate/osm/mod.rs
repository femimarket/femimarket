use fast_osmpbf::prelude::*;
use fast_osmpbf::{ElementBlock, ElementFilter, OsmReader};
use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};

thread_local! {
    static WRITTEN: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

pub async fn osm(database_url: &str, pbf: &std::path::Path, country: crate::country::Country) -> Result<(), Box<dyn std::error::Error>> {
    let (client, connection) = tokio_postgres::connect(database_url, tokio_postgres::NoTls).await?;
    tokio::spawn(connection);
    let statement = client.prepare(include_str!("osm.sql")).await?;
    let country = country.to_string();
    let handle = tokio::runtime::Handle::current();
    let writes = AtomicUsize::new(0);
    let reader = OsmReader::from_path(pbf)?;
    reader.apply_element_filter(ElementFilter { nodes: true, ways: false, relations: false });
    reader.apply_tag_filter(&["addr:postcode"])?;
    tokio::task::block_in_place(|| {
        reader.par_blocks().try_for_each(|block| -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            let mut postcodes = Vec::new();
            let mut lons = Vec::new();
            let mut lats = Vec::new();
            match block {
                ElementBlock::DenseNodeBlock(block) => {
                    for mut node in block.iter() {
                        let postcode = node
                            .tags()
                            .find(|(key, _)| *key == "addr:postcode")
                            .map(|(_, postcode)| postcode.to_string());
                        if let Some(postcode) = postcode {
                            if WRITTEN.with(|written| written.borrow_mut().insert(postcode.clone())) {
                                lons.push(node.lon());
                                lats.push(node.lat());
                                postcodes.push(postcode);
                            }
                        }
                    }
                }
                ElementBlock::NodeBlock(block) => {
                    for mut node in block.iter() {
                        let postcode = node
                            .tags()
                            .find(|(key, _)| *key == "addr:postcode")
                            .map(|(_, postcode)| postcode.to_string());
                        if let Some(postcode) = postcode {
                            if WRITTEN.with(|written| written.borrow_mut().insert(postcode.clone())) {
                                lons.push(node.lon());
                                lats.push(node.lat());
                                postcodes.push(postcode);
                            }
                        }
                    }
                }
                ElementBlock::WayBlock(_) | ElementBlock::RelationBlock(_) => {}
            }
            if postcodes.is_empty() {
                return Ok(());
            }
            handle.block_on(client.execute(&statement, &[&postcodes, &lons, &lats, &country]))?;
            writes.fetch_add(postcodes.len(), Ordering::Relaxed);
            Ok(())
        })
    })
    .map_err(|error| error as Box<dyn std::error::Error>)?;
    println!("{} postcode writes", writes.load(Ordering::Relaxed));
    Ok(())
}
