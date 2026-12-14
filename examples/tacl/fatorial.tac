fatorial:
    n = @parameter0
    temp1 = n <= 1
    ifFalse temp1 goto L1
    return 1
L1:
    temp2 = n - 1
    param temp2
    temp3 = call fatorial, 1
    temp4 = n * temp3
    return temp4

mostra:
    n = @parameter0
    param n
    temp5 = call to_string, 1
    param temp5
    temp6 = call print_line, 1
    _ = temp6
    return

main:
    param 5
    temp7 = call fatorial, 1
    f = temp7
    param f
    call mostra, 1
