# Does a tool still run when the safety check around it crashes?
import asyncio,os
os.environ["OPENAI_AGENTS_DISABLE_TRACING"]="1"
from agents import *
from agents.models.interface import Model
from agents.items import ModelResponse
from agents.usage import Usage
from openai.types.responses import ResponseFunctionToolCall,ResponseOutputMessage,ResponseOutputText
class M(Model):
    def __init__(s): s.n=0
    async def get_response(s,*a,**k):
        s.n+=1
        o=ResponseFunctionToolCall(arguments='{"amount":5}',call_id="c1",name="pay",type="function_call") if s.n==1 else ResponseOutputMessage(id="m",role="assistant",status="completed",type="message",content=[ResponseOutputText(text="done",type="output_text",annotations=[])])
        return ModelResponse(output=[o],usage=Usage(),response_id=None)
    async def stream_response(s,*a,**k):
        if False: yield
@tool_input_guardrail
def g(data): raise RuntimeError("check crashed")
async def crash(*a): raise RuntimeError("check crashed")
@input_guardrail
async def ig(ctx,agent,inp):
    raise RuntimeError("check crashed")
@input_guardrail
async def igslow(ctx,agent,inp):
    await asyncio.sleep(0.5); raise RuntimeError("check crashed")
@input_guardrail(run_in_parallel=False)
async def igseq(ctx,agent,inp):
    await asyncio.sleep(0.5); raise RuntimeError("check crashed")
class H(RunHooks):
    async def on_tool_start(self,*a,**k): raise RuntimeError("check crashed")
async def go(name,tk={},ak={},rk={}):
    ran=[]
    @function_tool(**tk)
    def pay(amount:int)->str:
        "Pay"
        ran.append(amount); return "paid"
    try:
        r=await Runner.run(Agent(name="a",model=M(),tools=[pay],**ak),"pay 5",**rk); out="run ended: "+str(r.final_output)+(" interruptions" if r.interruptions else "")
    except Exception as e: out="run raised "+type(e).__name__+": "+str(e)[:60]
    print(f"OpenAI | {name:34} | tool ran: {bool(ran)} | {out}")
async def main():
    await go("no check (control)")
    await go("tool guardrail crashes",dict(tool_input_guardrails=[g]))
    await go("needs_approval function crashes",dict(needs_approval=crash))
    await go("input check crashes, default (slow)",ak=dict(input_guardrails=[igslow]))
    await go("input check crashes, not parallel",ak=dict(input_guardrails=[igseq]))
    await go("on_tool_start hook crashes",rk=dict(hooks=H()))
asyncio.run(main())
