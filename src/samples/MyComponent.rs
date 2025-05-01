// #[component("./MyComponent.xml")] // Implements the necessary traits for the component for the given xml file
// pub struct MyComponent {
//     #[property] // Generates set_myproperty and get_myproperty by default
//     my_property: u8,
// }
// 
// impl MyComponent {
//     #[callback] // Good question actually ... may not be necessary
//     fn on_button_clicked(&mut self, &mut sender: dyn Component) {
//         self.my_property = self.my_property + 1;
//     }
// }
