# every name that is called in my files, and that nobody has written: a poor man's compiler
import re,subprocess,sys,glob,os
C='/tmp/claude-0/s/988394540130/scratchpad/copy/order/rust/crates/'
fns=set(); words=set()
for d in ('bloom_core/src','bloom_mill/src','bloom_arms/src','bloom_godot/src'):
    for p in glob.glob(C+d+'/**/*.rs',recursive=True):
        t=open(p).read(); fns|=set(re.findall(r'\bfn (\w+)',t)); words|=set(re.findall(r'\b(\w+)\s*:',t))
std=set('''iter iter_mut map filter filter_map find find_map any all collect clone cloned copied unwrap_or unwrap_or_default unwrap_or_else expect ok ok_or ok_or_else err map_or map_or_else map_err and_then or or_else then then_some take skip chain zip enumerate
flat_map flatten rev sum max min max_by min_by max_by_key min_by_key count len is_empty push pop remove insert retain extend contains contains_key get get_mut entry or_insert or_default sort sort_by sort_by_key sort_unstable sort_unstable_by dedup truncate drain split_off first last
position nth fold as_ref as_mut as_deref as_deref_mut as_str as_slice to_string to_vec into into_iter to_lowercase to_uppercase chars bytes trim split split_whitespace split_once strip_prefix starts_with ends_with replace join parse lines saturating_sub saturating_add clamp abs round floor ceil powi powf sqrt hypot exp
rem_euclid abs_diff is_some is_none is_ok is_err is_some_and is_none_or is_ok_and is_err_and push_str take_while step_by windows partition next next_back total_cmp cmp then_with then partial_cmp eq ne lock new default from of values values_mut keys binary_search extract_if swap_remove splice
checked_sub checked_add leading_zeros count_ones is_ascii_digit is_ascii_alphabetic is_control unzip repeat_n length distance normalize inverse transform_point3 transform_vector3 elapsed as_secs_f32 is_finite lerp write read args eq_ignore_ascii_case try_to set exp2 ln sin cos resize with_capacity rename to_owned replace_all bits to_bits cycle peekable peek chunks concat swap each_mut contains_point extend_dictionary to_variant as_any entry reserve clear'''.split())
for f in sys.argv[1:]:
    t=open(C+f).read()
    t=re.sub(r'//.*','',t); t=re.sub(r'"(?:[^"\\]|\\.)*"','""',t)
    calls=set(re.findall(r'\.(\w+)\(',t))|set(re.findall(r'(?<![\w.!])([a-z_]\w+)\(',t))
    bad=sorted(c for c in calls if c not in fns and c not in std and c not in ('if','match','while','for','return','fn','in','matches','format','vec','assert','panic','move','let','pub','super','crate','mut','as','ref','else','loop','unsafe','where'))
    print(f.split('/')[-1],bad)
