// @generated automatically by Diesel CLI.

diesel::table! {
    grievance_people (grievance_id, person_id) {
        grievance_id -> BigInt,
        person_id -> BigInt,
    }
}

diesel::table! {
    grievances (id) {
        id -> BigInt,
        owner_id -> BigInt,
        title -> Text,
        description -> Text,
        completed -> Bool,
        created_at -> Nullable<Timestamp>,
        updated_at -> Nullable<Timestamp>,
    }
}

diesel::table! {
    people (id) {
        id -> BigInt,
        owner_id -> BigInt,
        name -> Text,
    }
}

diesel::table! {
    todos (id) {
        id -> BigInt,
        owner_id -> BigInt,
        title -> Text,
        completed -> Bool,
    }
}

diesel::table! {
    users (id) {
        id -> BigInt,
        username -> Text,
        password_hash -> Text,
    }
}

diesel::joinable!(grievance_people -> grievances (grievance_id));
diesel::joinable!(grievance_people -> people (person_id));
diesel::joinable!(grievances -> users (owner_id));
diesel::joinable!(people -> users (owner_id));
diesel::joinable!(todos -> users (owner_id));

diesel::allow_tables_to_appear_in_same_query!(grievance_people, grievances, people, todos, users,);
