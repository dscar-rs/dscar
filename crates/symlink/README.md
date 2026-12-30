# dscar-symlink

Symbolic links on disk, written so that their path always holds either the
old link or the new one.

```rust no_run
use dscar_symlink::{Error, Found, create, find, remove};
use std::path::Path;

fn main() -> Result<(), Error> {
    let link = Path::new("config/current");
    create(link, Path::new("../releases/v2"))?;
    assert_eq!(find(link)?, Found::Symlink("../releases/v2".into()));
    remove(link)
}
```
