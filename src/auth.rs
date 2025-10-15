use crate::utils::input;

pub fn authenticate() -> std::io::Result<()> {
    println!("🦀 UserAuthenticateCLI —");

    loop {
        let username = input("Username: ")?;
        if username != "admin" {
            println!("Wrong username... try again");
            continue;
        }

        let password = input("Password: ")?;
        if password == "admin123" {
            println!("✅ Authenticated! Finished.");
            break;
        } else {
            println!("❌ Wrong password. Try again!");
        }
    }

    Ok(())
}
