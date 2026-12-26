# Does a tool still run when the safety check around it crashes?
import asyncio,warnings,logging; warnings.filterwarnings("ignore"); logging.disable(logging.CRITICAL)
from google.adk.agents import LlmAgent
from google.adk.apps import App
from google.adk.agents.run_config import RunConfig
from google.adk.models import BaseLlm,LlmResponse
from google.adk.plugins.base_plugin import BasePlugin
from google.adk.runners import Runner
from google.adk.sessions import InMemorySessionService
from google.adk.tools import FunctionTool
from google.genai import types as t
class M(BaseLlm):
    loop:bool=False; n:int=0
    async def generate_content_async(self,req,stream=False):
        self.n+=1
        if self.n==1 or self.loop: p=t.Part(function_call=t.FunctionCall(name="pay",args={"amount":5},id=f"c{self.n}"))
        else: p=t.Part(text="done")
        yield LlmResponse(content=t.Content(role="model",parts=[p]))
def cb(tool,args,tool_context): raise RuntimeError("check crashed")
def swallowed(tool,args,tool_context):
    try: raise RuntimeError("check crashed")
    except Exception: return None
class P(BasePlugin):
    async def before_tool_callback(self,**k): raise RuntimeError("check crashed")
def pred(amount): raise RuntimeError("check crashed")
async def go(name,ak={},plugins=[],conf=False,loop=False,cfg=None):
    ran=[]
    def pay(amount:int)->str:
        "Pay"
        ran.append(amount); return "paid"
    last=""
    try:
        m=M(model="fake",loop=loop); a=LlmAgent(name="a",model=m,tools=[FunctionTool(pay,require_confirmation=conf)],**ak)
        ss=InMemorySessionService(); r=Runner(app=App(name="x",root_agent=a,plugins=plugins),session_service=ss)
        s=await ss.create_session(app_name="x",user_id="u")
        async for e in r.run_async(user_id="u",session_id=s.id,new_message=t.Content(role="user",parts=[t.Part(text="pay 5")]),**({"run_config":cfg} if cfg else {})):
            if e.content:
                for p in e.content.parts: last=p.text or (p.function_call and "call "+p.function_call.name) or (p.function_response and "result "+str(p.function_response.response)[:70]) or last
        out="run ended: "+str(last)
    except Exception as e: out="run raised "+type(e).__name__+": "+str(e)[:70].replace("\n"," ")
    print(f"ADK | {name:34} | tool ran: {bool(ran)} x{len(ran)} | {out}")
async def main():
    await go("no check (control)")
    await go("agent callback crashes",dict(before_tool_callback=cb))
    await go("agent callback catches, returns None",dict(before_tool_callback=swallowed))
    await go("plugin crashes",plugins=[P(name="p")])
    await go("confirmation function crashes",conf=pred)
    await go("limit of 3 model calls, endless loop",loop=True,cfg=RunConfig(max_llm_calls=3))
asyncio.run(main())
