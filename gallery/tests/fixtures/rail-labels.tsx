import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { RailLabels } from "../../pages/rail-labels";

mount(() => (
  <Window id="main" defaultSize={{ width: 912, height: 768 }}>
    <RailLabels />
  </Window>
));
