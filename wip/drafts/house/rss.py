import subprocess,sys,resource,time
t=time.time(); r=subprocess.call(sys.argv[1:]); u=resource.getrusage(resource.RUSAGE_CHILDREN)
print(f'[{r}] largest {u.ru_maxrss//1024} MB, cpu {u.ru_utime+u.ru_stime:.1f} s, wall {time.time()-t:.1f} s',file=sys.stderr); sys.exit(r)
