class D extends Base {
  #x = 1;
  override m() {}
  static isD(o: object) { return #x in o; }
  static { init(); }
}
