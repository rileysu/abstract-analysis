trait Service { async fn call(&self) -> u32; fn stream(&self) -> impl Iterator<Item = u8> + '_; }
