function logged<T>(value: T, ctx: ClassMethodDecoratorContext) { return value; }
@sealed
class A {
  @logged method() {}
  @logged static s() {}
  @bound @logged() other() {}
  @(foo.bar[0]) x = 1;
}
export @sealed class B {}
@sealed export class C {}
