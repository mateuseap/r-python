var i = 0;
var soma = 0;
while i < 10:
    i = i + 1;
    if i == 3:
        continue;
    elif i > 8 or soma > 30:
        break;
    end;
    soma = soma + i;
end;
val ok = soma > 0 and not (i == 0);
