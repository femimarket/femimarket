#[derive(serde::Deserialize)]
pub struct Simulate {
    pub staffs: Vec<String>,
    pub shifts: Vec<String>,
    pub capacity: Vec<i64>,
    pub shift_blacklists: Vec<Vec<bool>>,
    pub pair_blacklists: Vec<Vec<bool>>,
}

pub fn simulate(input: &std::path::Path) -> Result<String, Box<dyn std::error::Error>> {
    let input: Simulate = serde_json::from_str(&std::fs::read_to_string(input)?)?;

    let model = std::env::temp_dir().join("simulate.mzn");
    std::fs::write(&model, include_str!("simulate.mzn"))?;

    let data = std::env::temp_dir().join("simulate.dzn");
    std::fs::write(
        &data,
        format!(
            "Staffs = {{{}}};\nShifts = {{{}}};\ncapacity = [{}];\nshift_blacklists = array2d(Staffs, Shifts, [{}]);\npair_blacklists = array2d(Staffs, Staffs, [{}]);\n",
            input.staffs.join(", "),
            input.shifts.join(", "),
            input
                .capacity
                .iter()
                .map(|places| places.to_string())
                .collect::<Vec<String>>()
                .join(", "),
            input
                .shift_blacklists
                .iter()
                .flatten()
                .map(|barred| barred.to_string())
                .collect::<Vec<String>>()
                .join(", "),
            input
                .pair_blacklists
                .iter()
                .flatten()
                .map(|barred| barred.to_string())
                .collect::<Vec<String>>()
                .join(", "),
        ),
    )?;

    let solved = std::process::Command::new("minizinc")
        .arg(&model)
        .arg(&data)
        .output()?;

    if !solved.status.success() {
        return Err(format!(
            "minizinc exited {}: {}",
            solved.status,
            String::from_utf8_lossy(&solved.stderr)
        )
        .into());
    }

    Ok(String::from_utf8(solved.stdout)?)
}
