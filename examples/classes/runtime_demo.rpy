class Counter:
    var n: Int = 0;
    val step: Int = 1;

    def inc(self: Counter) -> Unit:
        self.n = self.n + self.step;
    end;

    def add(self: Counter, k: Int) -> Unit:
        self.n = self.n + k;
    end;

    def twice(self: Counter) -> Int:
        self.inc();
        self.inc();
        return self.n;
    end;
end;

val a = Counter();
var _ = print("1. valor padrao de n: ");
var _ = print_line(a.n);

a.add(5);
var _ = print("2. depois de a.add(5): ");
var _ = print_line(a.n);

var _ = print("3. a.twice() devolve: ");
var _ = print_line(a.twice());

val b = a;
b.n = 100;
var _ = print("4. depois de b.n = 100, a.n vale: ");
var _ = print_line(a.n);

val c = Counter();
var _ = print("5. instancia nova comeca em: ");
var _ = print_line(c.n);

asserttrue(a == b, "a e b sao a mesma instancia");
asserttrue(a != c, "a e c sao instancias diferentes");
var _ = print_line("6. identidade: a == b e a != c");
