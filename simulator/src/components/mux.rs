pub fn mux2<T>(sel: bool, a: T, b: T) -> T {
    if sel { b } else { a }
}
