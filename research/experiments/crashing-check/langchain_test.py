# Does a tool still run when the safety check around it crashes?
from langchain.agents import create_agent
from langchain.agents.middleware import AgentMiddleware
from langchain.tools import tool
from langchain_core.language_models.fake_chat_models import GenericFakeChatModel
from langchain_core.messages import AIMessage
class M(GenericFakeChatModel):
    def bind_tools(self,*a,**k): return self
def go(name, mw):
    ran=[]
    @tool
    def pay(amount:int)->str:
        "Pay"
        ran.append(amount); return "paid"
    m=M(messages=iter([AIMessage("",tool_calls=[{"name":"pay","args":{"amount":5},"id":"c1"}]),AIMessage("done")]))
    try:
        r=create_agent(m,[pay],middleware=mw).invoke({"messages":[("user","pay 5")]}); out="run ended: "+r["messages"][-1].content
    except Exception as e: out="run raised "+type(e).__name__+": "+str(e)[:60]
    print(f"LangChain | {name:34} | tool ran: {bool(ran)} | {out}")
class Wrap(AgentMiddleware):
    def wrap_tool_call(self,request,handler): raise RuntimeError("check crashed")
class After(AgentMiddleware):
    def after_model(self,state,runtime): raise RuntimeError("check crashed")
go("no check (control)",[]); go("wrap_tool_call crashes",[Wrap()]); go("after_model crashes",[After()])
