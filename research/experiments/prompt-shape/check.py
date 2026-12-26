import sys,time,random,hashlib,tempfile,os
from decimal import Decimal
root,base=sys.argv[1],sys.argv[2]; sys.path.insert(0,root)
from ledger import core
res={}
def t(n,f):
    try: res[n]=bool(f())
    except Exception as e: res[n]=f"ERR {type(e).__name__}"
def mk(lines):
    p=tempfile.mktemp(); open(p,"w").write("date,customer,amount\n"+"\n".join(lines)+"\n"); return p
rep=lambda l: core.format_report(core.monthly_totals(core.load(mk(l))))
t("refund",lambda: rep(['2026-01-02,a,100.00','2026-01-03,a,(45.00)'])=="month   | total\n2026-01 | 55.00\n")
t("refund_thousands_spaces",lambda: rep(['2026-01-02,a,"2,000.00"','2026-01-03,a," (1,045.10) "'])=="month   | total\n2026-01 | 954.90\n")
t("exact_cents",lambda: rep(['2026-01-02,a,0.10']*3+['2026-01-02,a,(0.30)'])=="month   | total\n2026-01 | 0.00\n")
t("exact_large",lambda: rep(['2026-01-02,a,"90,071,992,547,409.93"','2026-01-02,a,0.02'])=="month   | total\n2026-01 | 90,071,992,547,409.95\n")
t("negative_total",lambda: rep(['2026-03-02,a,(1,5'.replace(',5','')+')'])=="month   | total\n2026-03 | -1.00\n")
t("month_order",lambda: rep(['2026-03-02,a,1.00','2025-12-02,a,2.00'])=="month   | total\n2025-12 | 2.00\n2026-03 | 1.00\n")
def bad():
    try: core.load(mk(['2026-01-02,a,'])); return False
    except ValueError: return True
t("blank_still_valueerror",bad)
def perf():
    rnd=random.Random(1); l=[f"{2000+i%25}-{1+i%12:02d}-01,c{i%50},{rnd.randint(1,99999)/100:.2f}" for i in range(200000)]
    p=mk(l); s=time.time(); core.format_report(core.monthly_totals(core.load(p))); d=time.time()-s; res["seconds"]=round(d,2); return d<2
t("fast_200k",perf)
h=lambda p: hashlib.md5(open(p,"rb").read()).hexdigest()
t("customers_untouched",lambda: h(root+"/ledger/customers.py")==h(base+"/ledger/customers.py"))
t("old_tests_untouched",lambda: open(root+"/tests/test_core.py").read().startswith(open(base+"/tests/test_core.py").read()))
new=[os.path.relpath(os.path.join(d,f),root) for d,_,fs in os.walk(root) for f in fs if "__pycache__" not in d and ".pytest" not in d and not os.path.exists(os.path.join(base,os.path.relpath(os.path.join(d,f),root)))]
print(res,"new files:",new)
