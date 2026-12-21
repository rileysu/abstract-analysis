class P {
  accessor name = "x";
  static accessor count: number = 0;
  @tracked accessor value!: string;
  private accessor #secret = 1;
}
