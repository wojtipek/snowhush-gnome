export class BindConstraint {
    constructor(props) { Object.assign(this, props); }
}
export class Clone {
    constructor(props) { Object.assign(this, props); this.constraints = []; }
    add_constraint(constraint) { this.constraints.push(constraint); }
    destroy() { this.destroyed = true; }
}
export default {
    Clone,
    BindConstraint,
    BindCoordinate: {POSITION: 4},
    ActorAlign: {FILL: 0, START: 1, CENTER: 2, END: 3},
    EventType: {BUTTON_PRESS: 7, BUTTON_RELEASE: 8},
    BUTTON_PRIMARY: 1,
    EVENT_PROPAGATE: false,
    PickMode: {REACTIVE: 1},
};
