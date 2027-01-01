"""Link game shader pairs against the Windows OpenGL driver without starting the game."""
import ctypes as c
import re
from pathlib import Path

def load(dll, name, result, *args):
    fn = getattr(dll, name)
    fn.restype, fn.argtypes = result, args
    return fn

def check():
    gl, gdi, user = c.windll.opengl32, c.windll.gdi32, c.windll.user32
    ptr, i, s = c.c_void_p, c.c_int, c.c_char_p
    window = load(user, "CreateWindowExW", ptr, i,c.c_wchar_p,c.c_wchar_p,i,i,i,i,i,ptr,ptr,ptr,ptr)(
        0,"STATIC","GLSL check",0,0,0,16,16,None,None,None,None)
    dc = load(user, "GetDC", ptr, ptr)(window)
    fmt = c.create_string_buffer(40)
    fmt[:10] = bytes([40,0,1,0,37,0,0,0,0,32])
    n = load(gdi,"ChoosePixelFormat",i,ptr,ptr)(dc,fmt)
    assert n and load(gdi,"SetPixelFormat",i,ptr,i,ptr)(dc,n,fmt)
    ctx = load(gl,"wglCreateContext",ptr,ptr)(dc)
    current = load(gl,"wglMakeCurrent",i,ptr,ptr)
    assert ctx and current(dc,ctx)
    addr = load(gl,"wglGetProcAddress",ptr,s)

    def fn(name,result,*args):
        return c.WINFUNCTYPE(result,*args)(addr(("gl"+name).encode()))

    def status(kind, obj, enum):
        ok, log = i(), c.create_string_buffer(4096)
        fn("Get"+kind+"iv",None,i,i,ptr)(obj,enum,c.byref(ok))
        fn("Get"+kind+"InfoLog",None,i,i,ptr,ptr)(obj,len(log),None,log)
        if not ok.value:
            raise RuntimeError(log.value.decode())

    for name in ["architecture","guard_shader","hands","post","surfaces","weapon_shader"]:
        source = (Path(__file__).resolve().parents[1]/"src"/(name+".rs")).read_text("utf8")
        pair = re.findall(r'r#"(#version 100.*?)"#',source,re.S)
        assert len(pair)==2
        program = fn("CreateProgram",i)()
        for part, code in zip([0x8B31,0x8B30],pair):
            shader = fn("CreateShader",i,i)(part)
            data = s(code.replace("BONE_COUNT","11").encode())
            fn("ShaderSource",None,i,i,ptr,ptr)(shader,1,c.byref(data),None)
            fn("CompileShader",None,i)(shader)
            status("Shader",shader,0x8B81)
            fn("AttachShader",None,i,i)(program,shader)
            fn("DeleteShader",None,i)(shader)
        fn("LinkProgram",None,i)(program)
        status("Program",program,0x8B82)
        fn("DeleteProgram",None,i)(program)
        print(name,"linked")
    current(None,None)
    load(gl,"wglDeleteContext",i,ptr)(ctx)
    load(user,"ReleaseDC",i,ptr,ptr)(window,dc)
    load(user,"DestroyWindow",i,ptr)(window)

if __name__ == "__main__":
    check()
