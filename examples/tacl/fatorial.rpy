def fatorial(n: Int) -> Int:
    if n <= 1:
        return 1;
    end;
    return n * fatorial(n - 1);
end;

def mostra(n: Int) -> Unit:
    var _ = print_line(to_string(n));
end;

val f = fatorial(5);
mostra(f);
