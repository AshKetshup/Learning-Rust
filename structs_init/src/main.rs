struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    print_user_content(&user1);
}

fn print_user_content(user: &User) {
    println!(
        "Is {} ({}) currently active? {} (signed for {} times)",
        user.username, user.email, user.active, user.sign_in_count
    );
}
