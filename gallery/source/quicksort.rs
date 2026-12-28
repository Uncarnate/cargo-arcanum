pub fn quicksort<T: Ord>(values: &mut [T]) {
    if values.len() < 2 {
        return;
    }
    let last = values.len() - 1;
    values.swap(last / 2, last);

    let mut pivot = 0;
    for current in 0..last {
        if values[current] < values[last] {
            values.swap(pivot, current);
            pivot += 1;
        }
    }
    values.swap(pivot, last);
    let (left, right) = values.split_at_mut(pivot);
    quicksort(left);
    quicksort(&mut right[1..]);
}
