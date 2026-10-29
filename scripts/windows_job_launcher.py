"""Narrow suspended Windows Job launcher; one owner per native handle.

Supports the QA seam's argument list, cwd, env, file/DEVNULL/STDOUT streams.
No PIPE/shell framework, Job limits, breakaway or whole-Job termination.
"""
import subprocess

class JobLaunchFailure(RuntimeError):
    def __init__(self,stage,code,cleanup):
        super().__init__(stage);self.stage,self.win_error,self.cleanup=stage,code,cleanup

class WindowsJobProcess:
    def __init__(self,args,*,cwd=None,env=None,stdout=None,stderr=None,stdin=None,
                 creationflags=subprocess.CREATE_NO_WINDOW if hasattr(subprocess,'CREATE_NO_WINDOW') else 0,api=None):
        self.args=args;self.api=api or NativeJobApi();self._handle=None;self.job_handle=None
        self._thread=None;self.returncode=None;self.pid=None;self.closed=False
        try:
            self.job_handle=self.api.create_job()
            self._handle,self._thread,self.pid=self.api.create_suspended(args,cwd,env,stdin,stdout,stderr,creationflags)
            self.api.assign(self.job_handle,self._handle)
            if self.api.member(self._handle,self.job_handle) is not True:raise OSError(0,'root Job membership false')
            self.api.resume(self._thread)
            self.api.close(self._thread);self._thread=None
        except Exception as error:
            cleanup={'rootStopped':self._handle is None,'cleanupErrors':[]}
            if self._handle is not None:
                try:
                    if self.poll() is None:self.terminate()
                    self.wait(timeout=3);cleanup['rootStopped']=True
                except Exception as failure:cleanup['cleanupErrors'].append({'stage':'original-root-cleanup','winError':getattr(failure,'winerror',0) or 0})
            # No child is admitted and no unrelated PID is opened on startup failure.
            for attr in ('_thread','_handle','job_handle'):
                handle=getattr(self,attr)
                if handle is not None:
                    try:self.api.close(handle)
                    except Exception as failure:cleanup['cleanupErrors'].append({'stage':'close-'+attr,'winError':getattr(failure,'winerror',0) or 0})
                    setattr(self,attr,None)
            self.closed=True
            raise JobLaunchFailure(getattr(error,'stage','job-launch-failure'),getattr(error,'winerror',0) or 0,cleanup) from None

    def poll(self):
        if self.closed:return self.returncode
        if self.returncode is None:self.returncode=self.api.poll(self._handle)
        return self.returncode

    def wait(self,timeout=None):
        if self.returncode is None:
            self.returncode=self.api.wait(self._handle,timeout,self.args)
        return self.returncode

    def terminate(self):
        if self.poll() is None:self.api.terminate(self._handle)

    def close(self):
        if self.closed:return
        if self.poll() is None:raise RuntimeError('cannot close a live created root without reaping it')
        # Ownership releases child query handles before the monitor calls this.
        if self._handle is not None:self.api.close(self._handle);self._handle=None
        if self.job_handle is not None:self.api.close(self.job_handle);self.job_handle=None
        self.closed=True

class NativeJobApi:
    def __init__(self):
        import ctypes as C
        from ctypes import wintypes as W
        import _winapi
        self.C,self.W,self.winapi=C,W,_winapi
        self.k=C.WinDLL('kernel32',use_last_error=True)
        declarations={
            'CreateJobObjectW':([W.LPVOID,W.LPCWSTR],W.HANDLE),
            'AssignProcessToJobObject':([W.HANDLE,W.HANDLE],W.BOOL),
            'IsProcessInJob':([W.HANDLE,W.HANDLE,C.POINTER(W.BOOL)],W.BOOL),
            'GetHandleInformation':([W.HANDLE,C.POINTER(W.DWORD)],W.BOOL),
            'ResumeThread':([W.HANDLE],W.DWORD),
        }
        for name,(args,result) in declarations.items():
            f=getattr(self.k,name);f.argtypes=args;f.restype=result

    def fail(self,stage):
        error=self.C.WinError(self.C.get_last_error());error.stage=stage;raise error

    def create_job(self):
        handle=self.k.CreateJobObjectW(None,None)
        if not handle:self.fail('CreateJobObjectW')
        flags=self.W.DWORD()
        if not self.k.GetHandleInformation(handle,self.C.byref(flags)):
            code=self.C.get_last_error();self.close(handle);self.C.set_last_error(code);self.fail('GetHandleInformation.job')
        if flags.value&1:
            self.close(handle);raise RuntimeError('Job unexpectedly inheritable')
        return handle

    def create_suspended(self,args,cwd,env,stdin,stdout,stderr,flags):
        import os,msvcrt
        w=self.winapi
        if not isinstance(args,(list,tuple)) or not args:raise ValueError('QA launcher requires a nonempty argument list')
        if flags not in (0,subprocess.CREATE_NO_WINDOW):raise ValueError('unsupported creation flags')
        handles=[];files=[]
        def stream(value,std,mode):
            if value==subprocess.PIPE:raise ValueError('PIPE is outside this QA launcher seam')
            if value is None:raw=w.GetStdHandle(std)
            elif value==subprocess.DEVNULL:
                fd=os.open(os.devnull,mode);files.append(fd);raw=msvcrt.get_osfhandle(fd)
            else:raw=msvcrt.get_osfhandle(value if isinstance(value,int) else value.fileno())
            if raw in (None,0,-1):
                fd=os.open(os.devnull,mode);files.append(fd);raw=msvcrt.get_osfhandle(fd)
            handle=w.DuplicateHandle(w.GetCurrentProcess(),raw,w.GetCurrentProcess(),0,True,w.DUPLICATE_SAME_ACCESS)
            handles.append(handle);return handle
        try:
            startup=subprocess.STARTUPINFO();startup.dwFlags|=subprocess.STARTF_USESTDHANDLES
            startup.hStdInput=stream(stdin,w.STD_INPUT_HANDLE,os.O_RDONLY)
            startup.hStdOutput=stream(stdout,w.STD_OUTPUT_HANDLE,os.O_WRONLY)
            startup.hStdError=startup.hStdOutput if stderr==subprocess.STDOUT else stream(stderr,w.STD_ERROR_HANDLE,os.O_WRONLY)
            startup.lpAttributeList={'handle_list':handles}
            # Exact command/cwd/env; no Python process-object owns these handles.
            hp,ht,pid,_=w.CreateProcess(None,subprocess.list2cmdline(args),None,None,True,
                flags|subprocess.CREATE_NO_WINDOW|0x00000004|0x00000400,
                env,str(cwd) if cwd is not None else None,startup)
            return hp,ht,pid
        finally:
            for handle in handles:w.CloseHandle(handle)
            for fd in files:os.close(fd)

    def assign(self,job,process):
        if not self.k.AssignProcessToJobObject(job,process):self.fail('AssignProcessToJobObject')

    def member(self,process,job):
        if not job:raise ValueError('specific Job handle required')
        result=self.W.BOOL()
        if not self.k.IsProcessInJob(process,job,self.C.byref(result)):self.fail('IsProcessInJob.root')
        return bool(result.value)

    def resume(self,thread):
        self.C.set_last_error(0)
        if self.k.ResumeThread(thread)!=1:self.fail('ResumeThread')

    def poll(self,process):
        if self.winapi.WaitForSingleObject(process,0)==self.winapi.WAIT_TIMEOUT:return None
        return self.winapi.GetExitCodeProcess(process)

    def wait(self,process,timeout,args):
        delay=self.winapi.INFINITE if timeout is None else max(0,int(timeout*1000))
        if self.winapi.WaitForSingleObject(process,delay)==self.winapi.WAIT_TIMEOUT:raise subprocess.TimeoutExpired(args,timeout)
        return self.winapi.GetExitCodeProcess(process)

    def terminate(self,process):self.winapi.TerminateProcess(process,1)
    def close(self,handle):self.winapi.CloseHandle(handle)
