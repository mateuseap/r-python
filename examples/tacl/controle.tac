main:
    i = 0
    soma = 0
L1:
    temp1 = i < 10
    ifFalse temp1 goto L2
    temp2 = i + 1
    i = temp2
    temp3 = i == 3
    ifFalse temp3 goto L3
    goto L1
    goto L4
L3:
    temp4 = i > 8
    if temp4 goto L5
    temp5 = soma > 30
    if temp5 goto L5
    temp6 = false
    goto L6
L5:
    temp6 = true
L6:
    ifFalse temp6 goto L4
    goto L2
L4:
    temp7 = soma + i
    soma = temp7
    goto L1
L2:
    temp8 = soma > 0
    ifFalse temp8 goto L7
    temp9 = i == 0
    temp10 = !temp9
    ifFalse temp10 goto L7
    temp11 = true
    goto L8
L7:
    temp11 = false
L8:
    ok = temp11
