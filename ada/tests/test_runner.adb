with AUnit.Reporters.Text;
with AUnit.Run;
with Suite;

procedure Test_Runner is
   procedure Run is new AUnit.Run.Test_Runner (Suite.Suite);
   Reporter : AUnit.Reporters.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
