class A {
  #x = 1;
  static #count = 0;
  static { A.#count++; }
  #m() { return this.#x; }
  get #g() { return 1; }
  static has(o) { return #x in o; }
}
