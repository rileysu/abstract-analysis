{ using r = open(); }
async function f() { await using c = await connect(); for (await using x of xs) {} }
