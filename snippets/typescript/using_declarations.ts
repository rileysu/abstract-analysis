function g() {
  using res = open();
  using a = open(), b = open();
  for (using x of items) {}
}
async function h() {
  await using conn = await connect();
  for (await using y of streams) {}
}
