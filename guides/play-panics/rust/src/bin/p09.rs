struct User {
    id: u32,
    name: &'static str,
}

fn main() {
    let users = [User { id: 1, name: "ana" }, User { id: 2, name: "ben" }];
    for id in [2, 3] {
        let user = users
            .iter()
            .find(|u| u.id == id)
            .expect("user should exist");
        println!("{id}: {}", user.name);
    }
}
