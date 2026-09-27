pub mod care {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareSolveRota {
        pub id: u64,                  // Offset 0..8   (8 bytes)
        pub availability: u64,        // Offset 8..16  (8 bytes)
        _pad: [u8; 48],               // Offset 16..64 (48 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareComputeNearbyShift {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub min: u32,                 // Offset 8..12  (4 bytes)
        pub max: u32,                 // Offset 12..16 (4 bytes)
        pub postcode: [u8; 10],       // Offset 16..26 (10 bytes)
        _pad: [u8; 38],               // Offset 26..64 (38 bytes)
    }
}

pub mod chat {

}

pub mod geo {
}

pub mod music {
   
}

pub mod travel {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct TravelComputeJourney {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub from_lat: f64,            // Offset 8..16  (8 bytes)
        pub from_long: f64,           // Offset 16..24 (8 bytes)
        pub to_lat: f64,              // Offset 24..32 (8 bytes)
        pub to_long: f64,             // Offset 32..40 (8 bytes)
        pub date: i32,                // Offset 40..44 (4 bytes)
        _pad: [u8; 20],               // Offset 44..64 (20 bytes)
    }
}

pub mod user {
}
