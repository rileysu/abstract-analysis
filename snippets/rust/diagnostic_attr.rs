#[diagnostic::on_unimplemented(message = "nope {Self}", label = "here")]
trait Marker {}
#[diagnostic::do_not_recommend]
impl Marker for u8 {}
