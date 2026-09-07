#[derive(Clone)]
pub struct Song {
    pub number: u32,
    pub title: String,
    pub composer: String,
    pub charter: String,
    pub difficulty: Vec<u32>,
}
pub fn load_song() -> Vec<Song> {
    vec![
        Song {
            number: 1,
            title: "".to_string(),
            composer: "Alice".to_string(),
            charter: "Charlie".to_string(),
            difficulty: vec![3, 7, 11, 14],
        },
        Song {
            number: 2,
            title: "Night Drive".to_string(),
            composer: "Bob".to_string(),
            charter: "Delta".to_string(),
            difficulty: vec![4, 8, 12, 15],
        },
        Song {
            number: 3,
            title: "Future Beat".to_string(),
            composer: "Eve".to_string(),
            charter: "Fox".to_string(),
            difficulty: vec![5, 9, 13, 16],
        },
        Song{
            number: 4,
            title: "+ERABY+E CONNEC+10N".to_string(),
            composer: "Camellia".to_string(),
            charter: "WFJax".to_string(),
            difficulty: vec![5, 10, 15, 17],
        },
        Song{
            number: 5,
            title: "Kyoukirannmann".to_string(),
            composer: "Leaf".to_string(),
            charter: "WFJax".to_string(),
            difficulty: vec![4, 7, 14, 16],
        },
        Song{
            number: 6,
            title: "ATHAZA".to_string(),
            composer: "Leaf".to_string(),
            charter: "WFJax".to_string(),
            difficulty: vec![3, 8, 15, 16],
        },
        Song {
            number: 7,
            title: "Some".to_string(),
            composer: "Some".to_string(),
            charter: "Some".to_string(),
            difficulty: vec![1, 6, 11, 16],
        },
        Song {
            number: 8,
            title: "Some".to_string(),
            composer: "Some".to_string(),
            charter: "Some".to_string(),
            difficulty: vec![1, 6, 11, 16],
        },
        Song {
            number: 9,
            title: "Some".to_string(),
            composer: "Some".to_string(),
            charter: "Some".to_string(),
            difficulty: vec![1, 6, 11, 16],
        },
        Song {
            number: 10,
            title: "Some".to_string(),
            composer: "Some".to_string(),
            charter: "Some".to_string(),
            difficulty: vec![1, 6, 11, 16],
        },
        Song {
            number: 11,
            title: "Some".to_string(),
            composer: "Some".to_string(),
            charter: "Some".to_string(),
            difficulty: vec![1, 6, 11, 16],
        },
        Song {
            number: 12,
            title: "Some".to_string(),
            composer: "Some".to_string(),
            charter: "Some".to_string(),
            difficulty: vec![1, 6, 11, 16],
        },
    ]
}