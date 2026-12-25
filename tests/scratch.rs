use ricemath_datelogic::zone::data::load_zone;
#[test]
fn scratch() {
    for z in ["Australia/Lord_Howe","Africa/Monrovia","Europe/Dublin","America/New_York","Asia/Kolkata","America/St_Johns","Etc/UTC"] {
        let d = load_zone(z).unwrap();
        println!("{z}: {:?}", d.footer);
    }
}
