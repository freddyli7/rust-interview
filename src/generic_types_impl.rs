trait Reader {
    fn read(&self) -> bool;
}

struct Man<R> {
    reader: R
}

impl<R> Man<R>
where R: Reader + Clone
{
    fn new(reader: R) -> Self {
        Man { reader }
    }

    fn work(&self) {
        let _ = self.reader.read();
    }
}


////


trait Animal {
    fn walk(&self); // method
    fn eat();// associated function
}

struct Dog {}

impl Animal for Dog {
    fn walk(&self) {
        todo!()
    }

    fn eat() {
        todo!()
    }
}

struct Cat {}

impl Animal for Cat {
    fn walk(&self) {
        todo!()
    }

    fn eat() {
        todo!()
    }
}

fn test_interview<A: Animal>(an: A) {
    an.walk();
    <Dog as Animal>::eat();
    <Cat as Animal>::eat();
}
