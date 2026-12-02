---- MODULE RaiRecoverMany_TTrace_1796212789 ----
EXTENDS Sequences, TLCExt, Toolbox, Naturals, TLC, RaiRecoverMany

_expression ==
    LET RaiRecoverMany_TEExpression == INSTANCE RaiRecoverMany_TEExpression
    IN RaiRecoverMany_TEExpression!expression
----

_trace ==
    LET RaiRecoverMany_TETrace == INSTANCE RaiRecoverMany_TETrace
    IN RaiRecoverMany_TETrace!trace
----

_inv ==
    ~(
        TLCGet("level") = Len(_TETrace)
        /\
        fv = (<<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>)
        /\
        cur = (<<2, 2, 2, 2, 2>>)
        /\
        S = ((0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> TRUE, fin |-> {}, locks |-> {[k |-> "E", b |-> <<1, 1>>, o |-> 1]}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]))
        /\
        sv = (<<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>)
        /\
        bf = (<<{}, {}, {}, {}>>)
        /\
        inst = (<<0, 0, 0, 0, 0>>)
        /\
        fn = (<<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>)
    )
----

_init ==
    /\ cur = _TETrace[1].cur
    /\ bf = _TETrace[1].bf
    /\ S = _TETrace[1].S
    /\ fn = _TETrace[1].fn
    /\ fv = _TETrace[1].fv
    /\ sv = _TETrace[1].sv
    /\ inst = _TETrace[1].inst
----

_next ==
    /\ \E i,j \in DOMAIN _TETrace:
        /\ \/ /\ j = i + 1
              /\ i = TLCGet("level")
        /\ cur  = _TETrace[i].cur
        /\ cur' = _TETrace[j].cur
        /\ bf  = _TETrace[i].bf
        /\ bf' = _TETrace[j].bf
        /\ S  = _TETrace[i].S
        /\ S' = _TETrace[j].S
        /\ fn  = _TETrace[i].fn
        /\ fn' = _TETrace[j].fn
        /\ fv  = _TETrace[i].fv
        /\ fv' = _TETrace[j].fv
        /\ sv  = _TETrace[i].sv
        /\ sv' = _TETrace[j].sv
        /\ inst  = _TETrace[i].inst
        /\ inst' = _TETrace[j].inst

\* Uncomment the ASSUME below to write the states of the error trace
\* to the given file in Json format. Note that you can pass any tuple
\* to `JsonSerialize`. For example, a sub-sequence of _TETrace.
    \* ASSUME
    \*     LET J == INSTANCE Json
    \*         IN J!JsonSerialize("RaiRecoverMany_TTrace_1796212789.json", _TETrace)

=============================================================================

 Note that you can extract this module `RaiRecoverMany_TEExpression`
  to a dedicated file to reuse `expression` (the module in the 
  dedicated `RaiRecoverMany_TEExpression.tla` file takes precedence 
  over the module `RaiRecoverMany_TEExpression` below).

---- MODULE RaiRecoverMany_TEExpression ----
EXTENDS Sequences, TLCExt, Toolbox, Naturals, TLC, RaiRecoverMany

expression == 
    [
        \* To hide variables of the `RaiRecoverMany` spec from the error trace,
        \* remove the variables below.  The trace will be written in the order
        \* of the fields of this record.
        cur |-> cur
        ,bf |-> bf
        ,S |-> S
        ,fn |-> fn
        ,fv |-> fv
        ,sv |-> sv
        ,inst |-> inst
        
        \* Put additional constant-, state-, and action-level expressions here:
        \* ,_stateNumber |-> _TEPosition
        \* ,_curUnchanged |-> cur = cur'
        
        \* Format the `cur` variable as Json value.
        \* ,_curJson |->
        \*     LET J == INSTANCE Json
        \*     IN J!ToJson(cur)
        
        \* Lastly, you may build expressions over arbitrary sets of states by
        \* leveraging the _TETrace operator.  For example, this is how to
        \* count the number of times a spec variable changed up to the current
        \* state in the trace.
        \* ,_curModCount |->
        \*     LET F[s \in DOMAIN _TETrace] ==
        \*         IF s = 1 THEN 0
        \*         ELSE IF _TETrace[s].cur # _TETrace[s-1].cur
        \*             THEN 1 + F[s-1] ELSE F[s-1]
        \*     IN F[_TEPosition - 1]
    ]

=============================================================================



Parsing and semantic processing can take forever if the trace below is long.
 In this case, it is advised to uncomment the module below to deserialize the
 trace from a generated binary file.

\*
\*---- MODULE RaiRecoverMany_TETrace ----
\*EXTENDS IOUtils, TLC, RaiRecoverMany
\*
\*trace == IODeserialize("RaiRecoverMany_TTrace_1796212789.bin", TRUE)
\*
\*=============================================================================
\*

---- MODULE RaiRecoverMany_TETrace ----
EXTENDS TLC, RaiRecoverMany

trace == 
    <<
    ([fv |-> <<<<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 1, 1, 1, 1>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 1, 1, 1>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 1, 1, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 1, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 1, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 1, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 1, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 2, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 2, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<1, 2, 2, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<2, 2, 2, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>]),
    ([fv |-> <<<<<<<<1, 1>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 1>>, <<0, 0>>>>, <<<<1, 2>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>, <<<<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>, <<<<0, 0>>, <<0, 0>>>>>>>>,cur |-> <<2, 2, 2, 2, 2>>,S |-> (0 :> [done |-> TRUE, fin |-> {}, locks |-> {}] @@ 1 :> [done |-> TRUE, fin |-> {}, locks |-> {[k |-> "E", b |-> <<1, 1>>, o |-> 1]}] @@ 2 :> [done |-> FALSE, fin |-> {}, locks |-> {}] @@ 3 :> [done |-> FALSE, fin |-> {}, locks |-> {}]),sv |-> <<<<<<TRUE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>,bf |-> <<{}, {}, {}, {}>>,inst |-> <<0, 0, 0, 0, 0>>,fn |-> <<<<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>, <<<<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>, <<FALSE, FALSE>>>>>>])
    >>
----


=============================================================================

---- CONFIG RaiRecoverMany_TTrace_1796212789 ----
CONSTANTS
    BLOCKS = 2
    E = 4
    IMPLIED = "off"
    SETTLED = TRUE
    PICKRULE = "prev"
    ATTACH = "strict"
    RENOTARIZE = TRUE
    NOEARLY = TRUE
    OWNER = "any"
    R2ORDER = "down"
    BYZ = "all"
    READY = { }
    FALLBACK <- RuleOn
    FORKONLY <- RuleOn

INVARIANT
    _inv

CHECK_DEADLOCK
    \* CHECK_DEADLOCK off because of PROPERTY or INVARIANT above.
    FALSE

INIT
    _init

NEXT
    _next

CONSTANT
    _TETrace <- _trace

ALIAS
    _expression
=============================================================================
\* Generated on Wed Dec 02 12:00:03 WET 2026