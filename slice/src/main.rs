fn main() {
    let sentence = String::from("Today is a Friday");
    let last_index = first_word_last_index(&sentence);
    let word1 = &sentence[0..last_index]; //Creates slice of the sentence starting from 0 to the
    //value of last_index, i.e. 5. Pictorial representation in docs

    let word_1 = first_word(&sentence);
    println!("Last index of first word in the sentence is {last_index}");
    println!("First word in the sentense is `{word1}`");
    println!("'{word1}' and '{word_1}' are the same");

    println!("---------------------------##--Numeric slices-------");
    let a = [1, 2, 3, 4, 5];

    let slice = &a[1..3]; // Creates a slice starting from the element of index=1, and ends at
    // index=3-1 or index=2. Resulting in an array containing [2,3]
    println!("Sliced array : {:?}", slice);
}

fn first_word_last_index(s: &String) -> usize {
    let bytes = s.as_bytes(); //Converts string into an array of bytes

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i; //If space is found, return the position
        }
    }

    s.len() //Or else return the length of the entire string
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
